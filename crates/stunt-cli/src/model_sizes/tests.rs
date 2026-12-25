use super::*;

fn row(id: u16, recipe: &str, kind: &str, moved: f32) -> RowSize {
    RowSize {
        id,
        recipe: recipe.to_owned(),
        kind: Some(kind.to_owned()),
        exact: false,
        flat: false,
        excuse: None,
        size: [1.0, 2.0, 1.0],
        shares: [1.0; 3],
        faults: Vec::new(),
        seated: Vec::new(),
        moved,
    }
}

fn rows() -> Vec<RowSize> {
    vec![
        row(0x10, "tree", "pine", 0.0),
        row(0x11, "tree", "oak", 0.5),
        row(0x12, "tree", "oak", 0.1),
        row(0x20, "wall", "brick", 0.0),
    ]
}

fn options(args: &[&str]) -> Result<Options, clap::Error> {
    Options::try_parse_from(std::iter::once("model-sizes").chain(args.iter().copied()))
}

fn ask(args: &[&str]) -> Result<String, String> {
    report(&options(args).map_err(|e| e.to_string())?, &rows())
}

#[test]
fn ids_is_one_line_of_the_rows_that_move_far() {
    assert_eq!(
        ask(&["--recipe", "tree", "--ids"]).unwrap(),
        "0x0011,0x0012\n"
    );
    assert_eq!(ask(&["--recipe", "wall", "--ids"]).unwrap(), "\n");
}

#[test]
fn a_recipes_rows_list_the_furthest_moved_first() {
    let out = ask(&["--recipe", "tree", "--kind", "oak,pine"]).unwrap();
    let ids: Vec<&str> = out.lines().filter_map(|l| l.get(..6)).collect();
    assert_eq!(ids, ["0x0011", "0x0012", "0x0010"]);
}

#[test]
fn the_summary_has_a_line_per_recipe_and_a_total() {
    let out = ask(&[]).unwrap();
    let names: Vec<&str> = out
        .lines()
        .filter_map(|l| l.split_whitespace().next())
        .collect();
    assert_eq!(names, ["recipe", "tree", "wall", "total"]);
    assert!(out.lines().last().unwrap().contains(" 4 "), "{out}");
}

#[test]
fn a_filter_that_matches_nothing_names_what_would() {
    let recipe = ask(&["--recipe", "hut"]).unwrap_err();
    assert!(recipe.ends_with("the recipes are tree, wall"), "{recipe}");
    let kind = ask(&["--recipe", "tree", "--kind", "brick"]).unwrap_err();
    assert!(kind.ends_with("its kinds are oak, pine"), "{kind}");
}

#[test]
fn draft_and_ids_need_a_recipe_and_exclude_each_other() {
    for args in [
        &["--draft"][..],
        &["--ids"],
        &["--kind", "oak"],
        &["--recipe", "tree", "--draft", "--ids"],
    ] {
        assert!(options(args).is_err(), "{args:?}");
    }
}
