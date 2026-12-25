use super::*;
use stunt_gen::fit::SizeRule;

use crate::prop_assets::parse_pack_dir;
use crate::test_support::{repo_assets, repo_source};

fn committed() -> Vec<RowSize> {
    row_sizes(&repo_assets(&repo_source())).expect("the committed pack")
}

#[test]
fn every_row_is_measured_and_an_exact_one_neither_faults_nor_moves() {
    let source = repo_source();
    let pack = crate::packs::read_pack(&repo_assets(&source), "stunt-gen")
        .expect("reads")
        .expect("a stunt-gen pack");
    let rows = committed();
    assert_eq!(rows.len(), pack.recipe.len(), "one entry a row");
    for row in rows.iter().filter(|r| r.exact) {
        assert!(row.faults.is_empty(), "{:#06X}: {:?}", row.id, row.faults);
        assert_eq!(row.moved, 0.0, "{:#06X}", row.id);
    }
}

/// Each `[off_size.<name>]` table of `text` by name, with the ids its comment line lists.
fn drafted(text: &str) -> Vec<(Vec<u16>, String, toml::Table)> {
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let Some(name) = line
            .strip_prefix("[off_size.")
            .and_then(|l| l.strip_suffix(']'))
        else {
            continue;
        };
        let header = lines[i - 1];
        let ids = header
            .split("0x")
            .skip(1)
            .map(|id| {
                let hex: String = id.chars().take(4).collect();
                u16::from_str_radix(&hex, 16).expect("an id")
            })
            .collect();
        let body: Vec<&str> = lines[i + 1..]
            .iter()
            .take_while(|l| !l.is_empty())
            .copied()
            .collect();
        let table = toml::from_str(&body.join("\n")).expect("a table");
        out.push((ids, name.to_owned(), table));
    }
    out
}

#[test]
fn every_drafted_table_excuses_its_seated_rows_and_stays_narrow() {
    let rows = committed();
    let source = repo_source();
    let assets = repo_assets(&source);
    let pack = crate::packs::read_pack(&assets, "stunt-gen")
        .expect("reads")
        .expect("a stunt-gen pack");
    let props = crate::island_features::load_props(&assets).expect("props");
    let budgets = shape_budgets(&assets).expect("budgets");

    let recipes: BTreeSet<&str> = rows.iter().map(|r| r.recipe.as_str()).collect();
    let mut excused = BTreeSet::new();
    let mut names = BTreeSet::new();
    for recipe in recipes {
        let text = draft_off_sizes(&rows, |r| r.recipe == recipe);
        for (ids, name, table) in drafted(&text) {
            assert!(
                names.insert((recipe, name.clone())),
                "{recipe} {name} twice"
            );
            let off = ["x", "y", "z"].map(|axis| {
                let range = table.get(axis)?.as_array()?;
                let at = |i: usize| -> f32 {
                    let share = range[i].as_float().expect("a share");
                    share.to_string().parse().expect("a share")
                };
                assert!(at(1) - at(0) <= WIDEST_TABLE + 1e-3, "{recipe} {name}");
                Some([at(0), at(1)])
            });
            for id in ids {
                let row = pack.recipe.iter().find(|r| r.id == id).expect("a row");
                let prop = props.iter().find(|p| p.id == id).expect("a prop");
                let (tris, placed) = budgets[&id];
                let site = recipe_site(row, prop, stunt_gen::budget(tris, placed)).expect("a box");
                let mut mesh = stunt_gen::recipe::build_row_as(
                    &row.recipe,
                    toml::Value::Table(row.params.clone()),
                    &site,
                    Some(FitMode::Exact),
                )
                .expect("builds");
                seat(&mut mesh);
                let rule = SizeRule {
                    off,
                    ..row.size_rule(prop)
                };
                let faults = size_faults(&mesh, site.size, &rule);
                assert!(faults.is_empty(), "{id:#06X} {name}: {faults:?}");
                excused.insert(id);
            }
        }
    }
    let unexcused: Vec<u16> = rows
        .iter()
        .filter(|r| !r.seated.is_empty() && !r.flat && r.excuse.is_none())
        .map(|r| r.id)
        .filter(|id| !excused.contains(id))
        .collect();
    assert!(unexcused.is_empty(), "{unexcused:04X?}");
}

/// A row of `shares` that is off its box along each axis it is not 1 on.
fn row(id: u16, shares: [f32; 3]) -> RowSize {
    let seated: Vec<SizeFault> = (0..3)
        .filter(|&axis| (shares[axis] - 1.0).abs() > 0.05)
        .map(|axis| SizeFault::Size {
            axis,
            share: shares[axis],
        })
        .collect();
    RowSize {
        id,
        recipe: "tree".to_owned(),
        kind: Some("pine".to_owned()),
        exact: false,
        flat: false,
        excuse: None,
        size: [4.0, 8.0, 2.0],
        shares,
        faults: seated.clone(),
        seated,
        moved: 0.0,
    }
}

#[test]
fn a_draft_splits_a_wide_group_and_skips_names_in_use() {
    let mut taken = row(9, [0.5, 1.0, 1.0]);
    taken.excuse = Some("pine".to_owned());
    taken.seated.clear();
    let rows = [
        row(1, [0.5, 1.0, 1.0]),
        row(2, [0.624, 1.0, 1.0]),
        row(3, [0.7, 1.0, 1.0]),
        taken,
    ];
    assert_eq!(
        draft_off_sizes(&rows, |_| true),
        "# tree 0x0001, 0x0002: off_size = \"pine_2\"\n[off_size.pine_2]\nreason = \"\"\n\
         x = [0.5, 0.63]\n\n\
         # tree 0x0003: off_size = \"pine_3\"\n[off_size.pine_3]\nreason = \"\"\n\
         x = [0.7, 0.7]\n\n"
    );
}

#[test]
fn a_fault_no_table_excuses_is_a_comment() {
    let mut low = row(1, [1.0; 3]);
    low.seated = vec![SizeFault::Height(0.5)];
    let text = draft_off_sizes(&[low], |_| true);
    assert_eq!(
        text,
        "# tree 0x0001: no table excuses this, seat or fix it: flat tile 0.500 m high\n"
    );
}

#[test]
fn a_row_past_the_table_it_names_is_a_comment() {
    let mut past = row(1, [0.5, 1.0, 1.0]);
    past.excuse = Some("thin".to_owned());
    assert_eq!(
        draft_off_sizes(&[past], |_| true),
        "# tree 0x0001 is past its off_size.thin: x is 0.50 of the box\n"
    );
}

/// A tree row naming the drafted table, under the draft as its author would commit it.
#[test]
fn a_draft_loads_once_it_has_a_reason() {
    let draft = draft_off_sizes(&[row(1, [0.5, 1.0, 1.0])], |_| true);
    let rows = "[[recipe]]\nid = 1\nrecipe = \"tree\"\noff_size = \"pine\"\n\
                params = { species = \"pine\", leaf = \"#546814\", bark = \"#837048\", trunk = 0.25, lobes = 4 }\n";
    let load = |draft: &str| {
        parse_pack_dir(
            ("packs/x/pack.toml", "[pack]\n"),
            &[("packs/x/tree.toml".to_owned(), format!("{draft}{rows}"))],
        )
    };
    let refused = load(&draft).err().expect("a blank reason").to_string();
    assert!(refused.contains("has no reason"), "{refused}");
    load(&draft.replace("reason = \"\"", "reason = \"A test.\"")).expect("loads");
}

#[test]
fn the_move_is_the_longest_between_matching_corners() {
    let mesh = |x: f32| OpenModelMesh {
        triangles: vec![([[0.0; 3], [x, 0.0, 0.0], [0.0, 1.0, 0.0]], 0)],
        ..OpenModelMesh::default()
    };
    assert_eq!(longest_move(&mesh(1.0), &mesh(4.0)), Some(3.0));
    assert_eq!(longest_move(&mesh(1.0), &OpenModelMesh::default()), None);
}

#[test]
fn centring_seats_a_floor_or_middle_fault_but_not_a_size_one() {
    let mut off = row(1, [0.5, 1.0, 1.0]);
    assert!(!off.seats(), "a size fault stays");
    off.faults.push(SizeFault::Centre { axis: 0, off: 1.0 });
    assert!(off.seats());
    off.seated.push(SizeFault::Centre { axis: 0, off: 1.0 });
    assert!(!off.seats(), "not cleared");
}

#[test]
fn a_visible_move_needs_a_look_without_a_fault() {
    let mut still = row(1, [1.0; 3]);
    assert!(!still.needs_look());
    still.moved = 0.09;
    assert!(still.needs_look(), "over 1% of 8 m");
}
