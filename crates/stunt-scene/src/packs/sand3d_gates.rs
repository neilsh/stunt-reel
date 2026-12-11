//! Gates on the committed sand3d pack (`assets/packs/sand3d/`, ADR 0069): each model as the
//! loader reads it fills its prop's box, stands on the ground, keeps within its triangle budget
//! and the palette, and the pack within its triangle total
//! (`work/2026-12/2394_shape-packs/plan.md` § Gates).

use std::collections::HashMap;

use crate::prop_assets::{load_glb, parse_pack, snap_distance};
use crate::test_support::{read_props, repo_assets, repo_source, workspace_root};
use stunt_core::contracts::MODE_13H_PALETTE;
use stunt_core::world::{OpenModelMesh, PropOpenModel};

/// The colours of the trial programs whose sheets the owner saw (the sand3d-eval trial's
/// `fitted.py`, `hard.py`, `buildings.py`, `camera_truck.py`, `heli_edit.py`, `rv_edit.py` and
/// `water_tower_edit.py`: every `#rrggbb` literal), less each true yellow (`OKLab` hue 75-115
/// degrees, chroma at least 0.12): the island palette has no true yellow, so a yellow part is
/// recoloured in its program, and a yellow here would set the bar loose. That drops `#f0b818`
/// (the school bus body) and `#c8a030`. Colour choices, not game bytes.
const TRIAL_COLOURS: [[u8; 3]; 84] = [
    [0, 0, 0],
    [30, 26, 26],
    [30, 30, 30],
    [30, 155, 230],
    [32, 32, 32],
    [34, 34, 34],
    [41, 35, 35],
    [41, 36, 36],
    [42, 38, 38],
    [42, 42, 42],
    [42, 74, 154],
    [42, 79, 154],
    [43, 43, 43],
    [51, 51, 51],
    [54, 54, 54],
    [54, 75, 83],
    [55, 51, 52],
    [58, 42, 32],
    [58, 52, 52],
    [58, 58, 58],
    [58, 58, 90],
    [58, 61, 66],
    [69, 69, 69],
    [70, 70, 70],
    [74, 62, 58],
    [74, 74, 74],
    [76, 106, 30],
    [79, 64, 55],
    [79, 106, 82],
    [85, 85, 85],
    [88, 88, 88],
    [90, 76, 72],
    [90, 106, 58],
    [95, 107, 82],
    [98, 102, 90],
    [102, 102, 102],
    [106, 94, 90],
    [106, 96, 96],
    [106, 106, 58],
    [106, 138, 122],
    [107, 95, 95],
    [107, 107, 107],
    [108, 122, 138],
    [119, 119, 116],
    [122, 58, 30],
    [122, 90, 60],
    [131, 127, 124],
    [136, 135, 127],
    [136, 136, 136],
    [138, 106, 62],
    [138, 116, 112],
    [138, 124, 120],
    [138, 126, 122],
    [138, 138, 90],
    [143, 138, 134],
    [153, 64, 64],
    [153, 151, 139],
    [153, 153, 153],
    [154, 154, 154],
    [155, 120, 79],
    [155, 151, 149],
    [155, 156, 152],
    [160, 32, 74],
    [160, 154, 150],
    [163, 158, 152],
    [163, 163, 162],
    [164, 156, 156],
    [170, 170, 170],
    [175, 173, 172],
    [180, 174, 174],
    [182, 176, 170],
    [184, 154, 98],
    [184, 188, 200],
    [187, 187, 187],
    [192, 32, 32],
    [192, 40, 60],
    [192, 42, 90],
    [201, 168, 92],
    [216, 210, 196],
    [222, 222, 211],
    [230, 230, 230],
    [232, 199, 122],
    [240, 138, 176],
    [242, 242, 242],
];

/// The farthest a sand3d model's colour may lie from the palette entry it snaps to
/// ([`snap_distance`]): the farthest of [`TRIAL_COLOURS`], rounded up in the third decimal.
/// Set by `#1e9be6` (0.0848); the next are `#f08ab0` (0.0638) and `#3a3a5a` (0.0585).
const PALETTE_BAR: f32 = 0.085;

/// [`PALETTE_BAR`] rounded up from the farthest trial colour.
#[test]
fn the_palette_bar_is_the_worst_trial_colour() {
    let mut far: Vec<(f32, [u8; 3])> = TRIAL_COLOURS
        .iter()
        .map(|&c| (snap_distance(c.map(f32::from), &MODE_13H_PALETTE), c))
        .collect();
    far.sort_by(|a, b| b.0.total_cmp(&a.0));
    assert!((PALETTE_BAR - (far[0].0 * 1000.0).ceil() / 1000.0).abs() < 1e-6);
}

/// The sand3d pack's rows loaded as the loader reads them: each prop id with its prop and mesh.
fn sand3d_models() -> Vec<(u16, PropOpenModel, OpenModelMesh)> {
    let root = workspace_root();
    let path = root.join("data/open/packs/sand3d.toml");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let pack = parse_pack(&text).expect("the sand3d pack parses");
    let props = read_props(&root.join("data/open")).expect("the open props read");
    let source = repo_source();
    let assets = repo_assets(&source);
    let mut models = Vec::new();
    for row in &pack.asset {
        for id in row.id.into_iter().chain(row.ids.iter().copied()) {
            let prop = props
                .iter()
                .find(|p| p.id == id)
                .unwrap_or_else(|| panic!("no open prop for id {id:#06X}"));
            for model in &row.models {
                let mesh = load_glb(
                    &assets,
                    &assets.pack_key(model),
                    &MODE_13H_PALETTE,
                    None,
                    None,
                    None,
                )
                .unwrap_or_else(|e| panic!("{model}: {e}"));
                models.push((id, prop.clone(), mesh));
            }
        }
    }
    assert!(!models.is_empty(), "the sand3d pack maps no models");
    models
}

/// How many (prop id, model) pairs `data/open/packs/sand3d.toml` maps, counted from the table
/// alone, so a gate that skipped a model fails.
fn table_models() -> usize {
    let path = workspace_root().join("data/open/packs/sand3d.toml");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let pack = parse_pack(&text).expect("the sand3d pack parses");
    pack.asset
        .iter()
        .map(|row| (usize::from(row.id.is_some()) + row.ids.len()) * row.models.len())
        .sum()
}

/// Each prop id's `(tris, near)` from `data/open/shapes.csv`, rows with no `tris` skipped.
fn budget_inputs() -> HashMap<u16, (u32, u32)> {
    let path = workspace_root().join("data/open/shapes.csv");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut lines = text.lines();
    let header: Vec<&str> = lines
        .next()
        .expect("shapes.csv has a header")
        .split(',')
        .collect();
    let column = |name: &str| {
        header
            .iter()
            .position(|h| *h == name)
            .unwrap_or_else(|| panic!("shapes.csv has no {name} column"))
    };
    let (id_col, tris_col, near_col) = (column("id"), column("tris"), column("near"));
    let mut budgets = HashMap::new();
    for line in lines.filter(|l| !l.trim().is_empty()) {
        let fields: Vec<&str> = line.split(',').collect();
        let get = |col: usize| fields.get(col).map_or("", |s| s.trim());
        let tris = get(tris_col);
        if tris.is_empty() {
            continue;
        }
        let id_text = get(id_col);
        let id = u16::from_str_radix(id_text.trim_start_matches("0x"), 16)
            .unwrap_or_else(|e| panic!("shapes.csv id {id_text:?}: {e}"));
        let tris = tris
            .parse::<u32>()
            .unwrap_or_else(|e| panic!("shapes.csv id {id_text:?} tris: {e}"));
        let near = get(near_col);
        let near = if near.is_empty() {
            0
        } else {
            near.parse::<u32>()
                .unwrap_or_else(|e| panic!("shapes.csv id {id_text:?} near: {e}"))
        };
        budgets.insert(id, (tris, near));
    }
    budgets
}

/// R7's budget for a shape of `tris` triangles and `near` near island placements, as
/// `stunt_reel.sand3d_pack.budget`: ten times `tris` clamped to 200..=2000, halved from 500
/// placements, never below `tris`.
fn budget(tris: u32, near: u32) -> u32 {
    const SCALE: u32 = 10;
    const FLOOR: u32 = 200;
    const CEILING: u32 = 2000;
    const HEAVY: u32 = 500;
    let mut full = (SCALE * tris).clamp(FLOOR, CEILING);
    if near >= HEAVY {
        full /= 2;
    }
    full.max(tris)
}

/// The least and greatest corner over every triangle corner of `mesh`.
fn extent(mesh: &OpenModelMesh) -> ([f32; 3], [f32; 3]) {
    let mut lo = [f32::INFINITY; 3];
    let mut hi = [f32::NEG_INFINITY; 3];
    for corner in mesh.triangles.iter().flat_map(|(t, _)| t.iter()) {
        for ((l, h), v) in lo.iter_mut().zip(hi.iter_mut()).zip(corner) {
            *l = l.min(*v);
            *h = h.max(*v);
        }
    }
    (lo, hi)
}

/// Each model's x, y and z sizes fill its prop box to within 1 %, so `box_fit` adds no turn.
#[test]
fn every_sand3d_model_fills_its_box_at_stretch_one() {
    let models = sand3d_models();
    let mut checked = 0usize;
    for (id, prop, mesh) in &models {
        let (lo, hi) = extent(mesh);
        let own = [hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]];
        let box_size = [
            prop.max[0] - prop.min[0],
            prop.max[1] - prop.min[1],
            prop.max[2] - prop.min[2],
        ];
        for (axis, (&own, &want)) in own.iter().zip(&box_size).enumerate() {
            assert!(
                (own - want).abs() <= want * 0.01,
                "prop {id:#06X} axis {axis}: mesh size {own} vs box size {want}"
            );
        }
        // `stunt-core` `world/open_model.rs` `box_fit` adds a quarter turn when the mesh's
        // longer horizontal axis is not the box's (both compared with `>=`).
        assert_eq!(
            own[0] >= own[2],
            box_size[0] >= box_size[2],
            "prop {id:#06X}: a quarter turn changes the longer horizontal axis"
        );
        checked += 1;
    }
    assert_eq!(
        checked,
        table_models(),
        "checked every model the table maps"
    );
    assert!(checked > 0, "the sand3d pack has no models");
}

/// Each model's lowest point stands on the ground: its least y is within 0.001 m of 0.
#[test]
fn no_sand3d_model_reaches_below_the_ground() {
    let models = sand3d_models();
    let mut checked = 0usize;
    for (id, _, mesh) in &models {
        let (lo, _) = extent(mesh);
        assert!(lo[1].abs() <= 0.001, "prop {id:#06X} has least y {}", lo[1]);
        checked += 1;
    }
    assert_eq!(
        checked,
        table_models(),
        "checked every model the table maps"
    );
    assert!(checked > 0, "the sand3d pack has no models");
}

/// Each model's triangle count is within its `shapes.csv` budget.
#[test]
fn every_sand3d_model_is_within_its_triangle_budget() {
    let models = sand3d_models();
    let budgets = budget_inputs();
    let mut checked = 0usize;
    for (id, _, mesh) in &models {
        let &(tris, near) = budgets
            .get(id)
            .unwrap_or_else(|| panic!("no tris for prop {id:#06X}"));
        let allowed = budget(tris, near);
        let count = u32::try_from(mesh.triangles.len()).expect("a triangle count fits u32");
        assert!(
            count <= allowed,
            "prop {id:#06X} draws {count} triangles, over its {allowed}"
        );
        checked += 1;
    }
    assert_eq!(
        checked,
        table_models(),
        "checked every model the table maps"
    );
    assert!(checked > 0, "the sand3d pack has no models");
}

/// The pack's distinct model files hold at most 1.6 million triangles together.
#[test]
fn the_sand3d_pack_holds_at_most_1_6m_unique_triangles() {
    let root = workspace_root();
    let path = root.join("data/open/packs/sand3d.toml");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let pack = parse_pack(&text).expect("the sand3d pack parses");
    let mut paths: Vec<String> = pack
        .asset
        .iter()
        .flat_map(|row| row.models.iter().cloned())
        .collect();
    paths.sort_unstable();
    paths.dedup();
    assert!(!paths.is_empty(), "the sand3d pack maps no models");
    let source = repo_source();
    let assets = repo_assets(&source);
    let mut total = 0usize;
    for model in &paths {
        let mesh = load_glb(
            &assets,
            &assets.pack_key(model),
            &MODE_13H_PALETTE,
            None,
            None,
            None,
        )
        .unwrap_or_else(|e| panic!("{model}: {e}"));
        total += mesh.triangles.len();
    }
    assert!(
        total <= 1_600_000,
        "the sand3d pack's distinct models hold {total} triangles"
    );
}

/// Every corner colour of every model lies within the palette bar of the island palette.
#[test]
fn every_sand3d_colour_is_near_the_island_palette() {
    let models = sand3d_models();
    let mut checked = 0usize;
    for (id, _, mesh) in &models {
        assert!(
            !mesh.corner_colours.is_empty(),
            "prop {id:#06X} has no corner colours"
        );
        for colour in &mesh.corner_colours {
            for corner in colour {
                let distance = snap_distance((*corner).map(f32::from), &MODE_13H_PALETTE);
                assert!(
                    distance <= PALETTE_BAR,
                    "prop {id:#06X} colour #{:02x}{:02x}{:02x} is {distance} from the palette",
                    corner[0],
                    corner[1],
                    corner[2]
                );
            }
        }
        checked += 1;
    }
    assert_eq!(
        checked,
        table_models(),
        "checked every model the table maps"
    );
    assert!(checked > 0, "the sand3d pack has no models");
}

/// [`budget`] matches every shared case in `tests/fixtures/sand3d/budget-cases.csv`.
#[test]
fn the_budget_matches_the_shared_cases() {
    let path = workspace_root().join("tests/fixtures/sand3d/budget-cases.csv");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut lines = text.lines();
    let header: Vec<&str> = lines
        .next()
        .expect("budget-cases.csv has a header")
        .split(',')
        .collect();
    let column = |name: &str| {
        header
            .iter()
            .position(|h| *h == name)
            .unwrap_or_else(|| panic!("budget-cases.csv has no {name} column"))
    };
    let (tris_col, near_col, budget_col) = (column("tris"), column("near"), column("budget"));
    let mut checked = 0usize;
    for line in lines.filter(|l| !l.trim().is_empty()) {
        let fields: Vec<&str> = line.split(',').collect();
        let get = |col: usize| fields.get(col).map_or("", |s| s.trim());
        let tris = get(tris_col)
            .parse::<u32>()
            .unwrap_or_else(|e| panic!("budget-cases.csv tris {line:?}: {e}"));
        let near = get(near_col)
            .parse::<u32>()
            .unwrap_or_else(|e| panic!("budget-cases.csv near {line:?}: {e}"));
        let want = get(budget_col)
            .parse::<u32>()
            .unwrap_or_else(|e| panic!("budget-cases.csv budget {line:?}: {e}"));
        assert_eq!(budget(tris, near), want, "budget({tris}, {near})");
        checked += 1;
    }
    assert!(checked >= 1, "budget-cases.csv has no cases");
}
