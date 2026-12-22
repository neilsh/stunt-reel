//! `stuntreel sound-catalogue --pages`: writes the catalogue tables of `sound-effects.md` and
//! `sound-dialogue.md` from the committed `sounds.csv` (generated) and `sound-labels.toml`
//! (hand-edited), beside them in `research/formats/audio/` (#2899).
//!
//! Each table sits between `<!-- sound-catalogue <file> -->` and `<!-- /sound-catalogue -->`
//! in its page; the text outside the markers is left as it is.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use serde::Deserialize;

use crate::sound_catalogue::SOUNDS_HEADER;

/// The folder, from the repository root, holding the data files and the pages.
pub(crate) const PAGES_DIR: &str = "research/formats/audio";
/// The generated inventory, `--table sounds --corpus` output.
const CSV_NAME: &str = "sounds.csv";
/// The hand-edited labels.
const LABELS_NAME: &str = "sound-labels.toml";
/// The effects page.
const EFFECTS_PAGE: &str = "sound-effects.md";
/// The dialogue page.
const DIALOGUE_PAGE: &str = "sound-dialogue.md";
/// The effect files, one table each, in page order.
const EFFECT_FILES: [&str; 3] = ["COMMNSND.SMP", "SNDFX1.SMP", "SNDFX2.SMP"];
/// The dialogue file.
const DIALOGUE_FILE: &str = "DIALOG.RES";
/// The line that ends a generated table.
const END_MARKER: &str = "<!-- /sound-catalogue -->";
/// A dialogue line longer than this is quoted on the effects page by its first
/// `QUOTE_KEEP` characters and `...`.
const QUOTE_MAX: usize = 50;
/// See `QUOTE_MAX`.
const QUOTE_KEEP: usize = 47;

/// `sound-labels.toml`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Labels {
    /// The categories a label may name.
    categories: Vec<String>,
    /// Labels by chunk id (`0xC302`).
    sounds: BTreeMap<String, Label>,
}

/// One effect's hand-edited label.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Label {
    /// What kind of sound it is, one of `Labels::categories`.
    category: String,
    /// What it sounds like; absent where a dialogue line with the same bytes gives its text.
    note: Option<String>,
    /// The unpatched build holds this item as a type-1 chunk (`†` on the page).
    #[serde(default)]
    unpatched_type_1: bool,
    /// Whether someone has listened to it (#2907).
    heard: Option<Heard>,
}

/// A by-ear check of a label.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Heard {
    /// The category and note were heard to be right (after any correction).
    Confirmed,
    /// Still in doubt, not known to have been listened to, or reworded since.
    Unsure,
}

/// The `sounds.csv` columns the pages show.
#[derive(Debug)]
struct Row {
    /// `0xC302`.
    id: String,
    /// The game file.
    file: String,
    /// Name from item 0 (the full line for dialogue).
    name: String,
    /// The type byte, `0x02`.
    kind: String,
    /// First four bytes of the SHA-256; equal values are copies.
    hash: String,
    /// A 1-byte item.
    stub: bool,
    /// Decoded length, `1.22`.
    seconds: String,
    /// Corpus films cueing it.
    films: u64,
    /// Its cues.
    cues: u64,
    /// Its cues with the loop bit.
    loops: u64,
}

/// Splits one CSV line into its fields, quoted as `csv_field` writes them (quotes doubled
/// inside quoted fields); an unclosed quote is an error.
pub(crate) fn split_line(line: &str) -> Result<Vec<String>, String> {
    let mut fields = Vec::new();
    let mut field = String::new();
    let mut chars = line.chars().peekable();
    let mut quoted = false;
    while let Some(c) = chars.next() {
        match (quoted, c) {
            (true, '"') if chars.peek() == Some(&'"') => {
                field.push('"');
                chars.next();
            }
            (true, '"') => quoted = false,
            (false, '"') if field.is_empty() => quoted = true,
            (false, ',') => fields.push(std::mem::take(&mut field)),
            _ => field.push(c),
        }
    }
    if quoted {
        return Err(format!("unclosed quote in `{line}`"));
    }
    fields.push(field);
    Ok(fields)
}

/// The rows of `sounds.csv`, which must carry the `--corpus` columns.
fn read_rows(csv: &str) -> Result<Vec<Row>, String> {
    let mut lines = csv.lines();
    if lines.next() != Some(SOUNDS_HEADER) {
        return Err(format!("{CSV_NAME}: the header is not `{SOUNDS_HEADER}`"));
    }
    let header: Vec<&str> = SOUNDS_HEADER.split(',').collect();
    let column = |name: &str| header.iter().position(|h| *h == name).unwrap_or(usize::MAX);
    let count = |fields: &[String], name: &str| -> Result<u64, String> {
        let text = fields.get(column(name)).map_or("", String::as_str);
        text.parse().map_err(|_| {
            let id = fields.first().map_or("", String::as_str);
            format!("{CSV_NAME}: `{name}` is `{text}` in row {id}: write it with --corpus")
        })
    };
    lines
        .map(|line| {
            let fields = split_line(line)?;
            if fields.len() != header.len() {
                return Err(format!("{CSV_NAME}: {} fields in `{line}`", fields.len()));
            }
            let text = |name: &str| fields.get(column(name)).cloned().unwrap_or_default();
            Ok(Row {
                id: text("chunk_id"),
                file: text("file"),
                name: text("name"),
                kind: text("type"),
                hash: text("sha256_8"),
                stub: text("stub") == "yes",
                seconds: text("seconds"),
                films: count(&fields, "films")?,
                cues: count(&fields, "cues")?,
                loops: count(&fields, "loop_cues")?,
            })
        })
        .collect()
}

/// `n` with commas between thousands.
fn thousands(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// `text` safe inside a table cell, trailing spaces (which the game's names carry) dropped.
fn cell(text: &str) -> String {
    text.trim_end().replace('|', "\\|")
}

/// The effects page's quote of a dialogue line.
fn quote(line: &str) -> String {
    let line = line.trim_end();
    if line.chars().count() > QUOTE_MAX {
        let head: String = line.chars().take(QUOTE_KEEP).collect();
        format!("{}...", head.trim_end())
    } else {
        line.to_string()
    }
}

/// Checks `labels` against `rows`: every non-stub effect has one label and no other row does,
/// and each names a listed category.
fn check_labels(labels: &Labels, rows: &[Row]) -> Result<(), String> {
    let categories: BTreeSet<&str> = labels.categories.iter().map(String::as_str).collect();
    if categories.len() != labels.categories.len() {
        return Err(format!("{LABELS_NAME}: `categories` repeats a name"));
    }
    let effects: BTreeSet<&str> = rows
        .iter()
        .filter(|row| row.file != DIALOGUE_FILE && !row.stub)
        .map(|row| row.id.as_str())
        .collect();
    for (id, label) in &labels.sounds {
        if !effects.contains(id.as_str()) {
            return Err(format!(
                "{LABELS_NAME}: `{id}` is not a non-stub effect in {CSV_NAME}"
            ));
        }
        if label.heard.is_some() && label.note.is_none() {
            return Err(format!(
                "{LABELS_NAME}: `{id}` has `heard` but no `note` to check"
            ));
        }
        if !categories.contains(label.category.as_str()) {
            return Err(format!(
                "{LABELS_NAME}: `{id}` names category `{}`, not in `categories`",
                label.category
            ));
        }
    }
    if let Some(missing) = effects.iter().find(|id| !labels.sounds.contains_key(**id)) {
        return Err(format!("{LABELS_NAME}: no label for `{missing}`"));
    }
    Ok(())
}

/// The waveform note cell of effect `row`: its label's note, then each other item with the
/// same bytes (a dialogue line with its text).
fn note_cell(row: &Row, label: &Label, rows: &[Row]) -> Result<String, String> {
    let mut parts = Vec::new();
    if let Some(note) = &label.note {
        parts.push(match label.heard {
            None => note.clone(),
            Some(Heard::Confirmed) => format!("{note} (heard)"),
            Some(Heard::Unsure) => format!("{note} (?)"),
        });
    }
    for twin in rows
        .iter()
        .filter(|twin| twin.hash == row.hash && twin.id != row.id && !twin.stub)
    {
        if twin.file == DIALOGUE_FILE {
            parts.push(format!("= `{}` \"{}\"", twin.id, quote(&twin.name)));
        } else {
            parts.push(format!("= `{}`", twin.id));
        }
    }
    if parts.is_empty() {
        return Err(format!(
            "{LABELS_NAME}: `{}` has no note and no dialogue line shares its bytes",
            row.id
        ));
    }
    Ok(cell(&parts.join("; ")))
}

/// The table of effect file `file`, stubs in a row one line.
fn effects_table(file: &str, rows: &[Row], labels: &Labels) -> Result<String, String> {
    let mut out = String::from(
        "| Id | Name | Sec | Category | Films / cues | Waveform note |\n\
         |---|---|---|---|---|---|\n",
    );
    let items: Vec<&Row> = rows.iter().filter(|row| row.file == file).collect();
    let mut i = 0;
    while let Some(row) = items.get(i) {
        if row.stub {
            let rest = items.get(i..).unwrap_or_default();
            let run = rest
                .iter()
                .take_while(|next| next.stub && next.kind == row.kind)
                .count();
            let last = rest
                .get(run.saturating_sub(1))
                .map_or(row.id.as_str(), |last| last.id.as_str());
            let (ids, count) = if run == 1 {
                (format!("`{}`", row.id), String::new())
            } else {
                (format!("`{}`-`{last}`", row.id), format!(" ({run} items)"))
            };
            let byte = row.kind.trim_start_matches("0x");
            let _ = writeln!(
                out,
                "| {ids} | (none){count} | - | stub | - | 1-byte `{byte}` stub, no sound |"
            );
            i += run;
            continue;
        }
        let label = labels
            .sounds
            .get(&row.id)
            .ok_or_else(|| format!("{LABELS_NAME}: no label for `{}`", row.id))?;
        let dagger = if label.unpatched_type_1 { " †" } else { "" };
        let loops = if row.loops > 0 {
            format!(" ({} loop)", thousands(row.loops))
        } else {
            String::new()
        };
        let _ = writeln!(
            out,
            "| `{}` | {}{dagger} | {} | {} | {} / {}{loops} | {} |",
            row.id,
            cell(&row.name),
            row.seconds,
            cell(&label.category),
            thousands(row.films),
            thousands(row.cues),
            note_cell(row, label, rows)?,
        );
        i += 1;
    }
    Ok(out)
}

/// The dialogue table.
fn dialogue_table(rows: &[Row]) -> String {
    let mut out = String::from("| Id | Line | Sec |\n|---|---|---|\n");
    for row in rows.iter().filter(|row| row.file == DIALOGUE_FILE) {
        let seconds = if row.stub { "-" } else { row.seconds.as_str() };
        let _ = writeln!(out, "| `{}` | {} | {seconds} |", row.id, cell(&row.name));
    }
    out
}

/// `page` with the table between `file`'s markers replaced by `table`.
fn splice(page: &str, name: &str, file: &str, table: &str) -> Result<String, String> {
    let start = format!("<!-- sound-catalogue {file} -->\n");
    let begin = page
        .find(&start)
        .ok_or_else(|| format!("{name}: no `{}` line", start.trim_end()))?
        + start.len();
    let (head, rest) = page.split_at(begin);
    let end = rest
        .find(END_MARKER)
        .ok_or_else(|| format!("{name}: no `{END_MARKER}` after `{}`", start.trim_end()))?;
    let (_, tail) = rest.split_at(end);
    Ok(format!("{head}\n{table}\n{tail}"))
}

/// The two pages with their tables written from `csv` and `labels`: `(effects, dialogue)`.
fn render(
    csv: &str,
    labels: &str,
    effects_page: &str,
    dialogue_page: &str,
) -> Result<(String, String), String> {
    let rows = read_rows(csv)?;
    let labels: Labels = toml::from_str(labels).map_err(|e| format!("{LABELS_NAME}: {e}"))?;
    check_labels(&labels, &rows)?;
    let mut effects = effects_page.to_string();
    for file in EFFECT_FILES {
        effects = splice(
            &effects,
            EFFECTS_PAGE,
            file,
            &effects_table(file, &rows, &labels)?,
        )?;
    }
    let dialogue = splice(
        dialogue_page,
        DIALOGUE_PAGE,
        DIALOGUE_FILE,
        &dialogue_table(&rows),
    )?;
    Ok((effects, dialogue))
}

/// Rewrites the tables of the two pages in `dir` and names the pages that changed.
pub(crate) fn write(dir: &Path) -> Result<Vec<String>, String> {
    let read = |name: &str| {
        let path = dir.join(name);
        fs::read_to_string(&path).map_err(|e| format!("read {}: {e}", path.display()))
    };
    let (old_effects, old_dialogue) = (read(EFFECTS_PAGE)?, read(DIALOGUE_PAGE)?);
    let (effects, dialogue) = render(
        &read(CSV_NAME)?,
        &read(LABELS_NAME)?,
        &old_effects,
        &old_dialogue,
    )?;
    let mut changed = Vec::new();
    for (name, old, new) in [
        (EFFECTS_PAGE, old_effects, effects),
        (DIALOGUE_PAGE, old_dialogue, dialogue),
    ] {
        if old != new {
            let path = dir.join(name);
            fs::write(&path, new).map_err(|e| format!("write {}: {e}", path.display()))?;
            changed.push(name.to_string());
        }
    }
    Ok(changed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::workspace_root;

    /// A `sounds.csv` row with the given id, file, name, hash and stub flag.
    fn row(id: &str, file: &str, name: &str, hash: &str, stub: bool) -> String {
        let (stub, figures) = if stub {
            ("yes", ",,,,,,")
        } else {
            ("no", "100,0.01,50,-6.0,0,0,")
        };
        format!(
            "{id},{file},0x00,1,{},0x02,9,{hash},{stub},{figures}3,1234,2",
            crate::xmidi_catalogue::csv_field(name)
        )
    }

    /// Pages holding only the markers.
    fn pages() -> (String, String) {
        let mut effects = String::new();
        for file in EFFECT_FILES {
            let _ = write!(effects, "<!-- sound-catalogue {file} -->\n{END_MARKER}\n");
        }
        let dialogue =
            format!("# D\n\n<!-- sound-catalogue {DIALOGUE_FILE} -->\nold\n{END_MARKER}\ntail\n");
        (effects, dialogue)
    }

    #[test]
    fn tables_join_labels_copies_and_stubs() {
        let csv = [
            SOUNDS_HEADER.to_string(),
            row("0xC302", "COMMNSND.SMP", "Wait", "aa", false),
            row("0xC303", "COMMNSND.SMP", "Bang", "bb", false),
            row("0xC402", "SNDFX1.SMP", "", "00", true),
            row("0xC403", "SNDFX1.SMP", "", "00", true),
            row("0xC502", "SNDFX2.SMP", "Bang #2", "bb", false),
            row(
                "0xBF02",
                "DIALOG.RES",
                "Wait a minute, back is up, up is down, left is... um, left",
                "aa",
                false,
            ),
        ]
        .join("\n");
        let labels = r#"
            categories = ["voice", "explosion"]
            [sounds]
            0xC302 = { category = "voice" }
            0xC303 = { category = "explosion", note = "decaying", heard = "confirmed" }
            0xC502 = { category = "explosion", note = "a|b", unpatched_type_1 = true, heard = "unsure" }
        "#;
        let (effects, dialogue) = pages();
        let (effects, dialogue) = render(&csv, labels, &effects, &dialogue).expect("render");
        assert!(effects.contains(
            "| `0xC302` | Wait | 0.01 | voice | 3 / 1,234 (2 loop) | = `0xBF02` \"Wait a minute, back is up, up is down, left is....\" |"
        ), "{effects}");
        assert!(
            effects.contains("| decaying (heard); = `0xC502` |"),
            "{effects}"
        );
        assert!(effects.contains("| `0xC402`-`0xC403` | (none) (2 items) | - | stub | - | 1-byte `02` stub, no sound |"), "{effects}");
        assert!(effects.contains("| `0xC502` | Bang #2 † |"), "{effects}");
        assert!(effects.contains("| a\\|b (?); = `0xC303` |"), "{effects}");
        assert!(
            dialogue
                .starts_with("# D\n\n<!-- sound-catalogue DIALOG.RES -->\n\n| Id | Line | Sec |"),
            "{dialogue}"
        );
        assert!(
            dialogue.ends_with("| 0.01 |\n\n<!-- /sound-catalogue -->\ntail\n"),
            "{dialogue}"
        );
        let (again, _) = render(&csv, labels, &effects, &dialogue).expect("render twice");
        assert_eq!(again, effects, "rendering is idempotent");
    }

    #[test]
    fn labels_must_cover_exactly_the_effects() {
        let csv = [
            SOUNDS_HEADER.to_string(),
            row("0xC302", "COMMNSND.SMP", "Bang", "aa", false),
        ]
        .join("\n");
        let (effects, dialogue) = pages();
        let cases = [
            ("categories = []\n[sounds]\n", "no label for `0xC302`"),
            (
                "categories = [\"x\"]\n[sounds]\n0xC302 = { category = \"y\", note = \"n\" }",
                "category `y`",
            ),
            (
                "categories = [\"x\"]\n[sounds]\n0xC302 = { category = \"x\", note = \"n\" }\n0xC303 = { category = \"x\", note = \"n\" }",
                "`0xC303` is not",
            ),
            (
                "categories = [\"x\"]\n[sounds]\n0xC302 = { category = \"x\" }",
                "has no note",
            ),
            (
                "categories = [\"x\"]\n[sounds]\n0xC302 = { category = \"x\", heard = \"unsure\" }",
                "no `note` to check",
            ),
            (
                "categories = [\"x\"]\n[sounds]\n0xC302 = { category = \"x\", nte = \"n\" }",
                "unknown field",
            ),
        ];
        for (labels, want) in cases {
            let err = render(&csv, labels, &effects, &dialogue).expect_err(labels);
            assert!(err.contains(want), "{labels}: {err}");
        }
    }

    #[test]
    fn a_csv_without_corpus_columns_is_refused() {
        let csv = format!(
            "{SOUNDS_HEADER}\n0xC302,COMMNSND.SMP,0xC3,1,Bang,0x02,9,aa,no,100,0.01,50,-6.0,0,0,,,"
        );
        let (effects, dialogue) = pages();
        let err = render(&csv, "categories = []\n[sounds]\n", &effects, &dialogue)
            .expect_err("no corpus");
        assert!(err.contains("--corpus"), "{err}");
    }

    #[test]
    fn quoted_fields_split() {
        assert_eq!(
            split_line(r#"a,"b, ""c""",,d"#).expect("split"),
            ["a", "b, \"c\"", "", "d"]
        );
        split_line("a,\"b").expect_err("an unclosed quote");
    }

    /// The committed pages are what `--pages` writes from the committed data files.
    #[test]
    fn committed_pages_match_their_data() {
        let read = |path: std::path::PathBuf| {
            fs::read_to_string(&path)
                .expect("read")
                .replace("\r\n", "\n")
        };
        let effects = read(workspace_root().join("research/formats/audio/sound-effects.md"));
        let dialogue = read(workspace_root().join("research/formats/audio/sound-dialogue.md"));
        let (want_effects, want_dialogue) = render(
            &read(workspace_root().join("research/formats/audio/sounds.csv")),
            &read(workspace_root().join("research/formats/audio/sound-labels.toml")),
            &effects,
            &dialogue,
        )
        .expect("render");
        let hint =
            "run `mise run sound-catalogue -- --pages`; edit sound-labels.toml, not the tables";
        assert!(
            want_effects == effects,
            "sound-effects.md tables differ from the data: {hint}"
        );
        assert!(
            want_dialogue == dialogue,
            "sound-dialogue.md table differs from the data: {hint}"
        );
    }
}
