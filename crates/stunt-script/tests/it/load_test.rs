//! Loading: what is refused before any rule is checked.

use stunt_script::{FORMAT_VERSION, load, trailing_id};

use super::{BARN_RUN, edited};

fn refused(text: &str) -> String {
    load(text).expect_err("the script is refused").to_string()
}

#[test]
fn the_example_loads() {
    let script = load(BARN_RUN).expect("the example loads");
    assert_eq!(script.format_version, FORMAT_VERSION);
    assert_eq!(script.order, ["attack"]);
    let cameras: Vec<&String> = script.scenes["attack"].cameras.keys().collect();
    assert_eq!(cameras, ["chase", "wide"]);
}

#[test]
fn a_missing_version_is_refused() {
    let text = edited(&[("format_version = 1\n", "")]);
    assert_eq!(
        refused(&text),
        "no format_version; add \"format_version = 1\" at the top"
    );
}

#[test]
fn another_version_is_refused() {
    let text = edited(&[(
        "format_version = 1\n",
        "format_version = 2\nshared_sets = {}\n",
    )]);
    assert_eq!(
        refused(&text),
        "this script is format_version 2, but this stuntreel reads version 1"
    );
}

#[test]
fn an_unknown_field_names_its_line() {
    let text = edited(&[("zoom = 1.2\n", "pth = []\n")]);
    let line = 1 + text
        .lines()
        .position(|l| l == "pth = []")
        .expect("the line");
    let message = refused(&text);
    assert!(
        message.starts_with(&format!("line {line}: ")) && message.contains("pth"),
        "{message}"
    );
}

#[test]
fn an_actor_written_twice_is_refused() {
    let text = format!("{BARN_RUN}\n[scenes.attack.actors.camel]\nat = [0, 0, 0]\n");
    let message = refused(&text);
    assert!(message.contains("duplicate"), "{message}");
}

#[test]
fn a_wrong_time_says_what_it_takes() {
    let text = edited(&[(r#"[[0, "chase"], [3, "wide"]]"#, r#"[[true, "chase"]]"#)]);
    let message = refused(&text);
    assert!(
        message.contains("a time is seconds or a mark's name"),
        "{message}"
    );
}

#[test]
fn a_row_with_the_wrong_number_of_entries_is_refused() {
    for (from, to) in [
        (r#"[3, "wide"]"#, r#"[3, "wide", 1]"#),
        (r#"[["hit", "bang"]]"#, r#"[["hit", "bang", "bang"]]"#),
        ("[5, 0, -25, 6]", "[5, 0, -25]"),
        ("[5, 0, -25, 6]", "[5, 0, -25, 6, 7]"),
        ("at = [7, 9, 1.5]", "at = [7, 9, 1.5, 2]"),
        ("zoom = 1.2", "zoom = [[0, 1, 2]]"),
        ("field = [3180, -2560]", "field = [3180, -2560, 4]"),
        (
            "sounds = [",
            "captions = [[1, \"a\", \"b\", \"c\"]]\nsounds = [",
        ),
    ] {
        let text = edited(&[(from, to)]);
        assert!(load(&text).is_err(), "{to} loads");
    }
}

#[test]
fn whole_numbers_and_decimals_both_load() {
    let decimals = edited(&[("length = 8\n", "length = 8.0\n")]);
    assert_eq!(
        load(&decimals).expect("loads"),
        load(BARN_RUN).expect("loads")
    );
}

#[test]
fn an_id_is_read_from_the_end_of_the_text() {
    assert_eq!(trailing_id("Sopwith Camel 0x7F19"), Some(0x7F19));
    assert_eq!(trailing_id("0xc319"), Some(0xC319));
    for text in ["Sopwith Camel", "0x0", "0x12345", "0x7F19 camel", "0x+1F"] {
        assert_eq!(trailing_id(text), None, "{text}");
    }
}
