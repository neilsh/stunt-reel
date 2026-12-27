//! Gates on the committed stunt-gen pack (`data/open/packs/stunt-gen/`, #2449): each row's model as
//! the loader builds it is its prop's box's size at stretch one, or the share its row declares,
//! stands on the ground, keeps within
//! its `shapes.csv` triangle budget and near the island palette, and builds the same twice.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::prop_assets::{PackFile, build_recipe, shape_budgets, snap_distance, snap_index};
use crate::test_support::{read_props, repo_assets, repo_source, workspace_root};
use stunt_core::contracts::{GroundKind, MODE_13H_PALETTE, Sheen, WindowMode};
use stunt_core::island_palette::{GREY_CHROMA, IslandPalette, oklab};
use stunt_core::world::{NIGHT_FACE_ENTRIES, OpenModelMesh, PropOpenModel};
use stunt_gen::fit::{SizeFault, SizeRule, size_faults};

/// The colours of the trial programs whose sheets the owner saw (the sand3d-eval trial's
/// `fitted.py`, `hard.py`, `buildings.py`, `camera_truck.py`, `heli_edit.py`, `rv_edit.py` and
/// `water_tower_edit.py`: every `#rrggbb` literal), less each true yellow (`OKLab` hue 75-115
/// degrees, chroma at least 0.12): the raw palette the gate measures against has no true yellow, so a yellow part is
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

/// The farthest a recipe swatch or paint may lie from the palette entry it snaps to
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

/// Each prop id's `(tris, placed)` as the loader budgets it, rows with no `tris` skipped.
fn budget_inputs() -> HashMap<u16, (u32, u32)> {
    shape_budgets(&repo_assets(&repo_source())).expect("the shape tables read")
}

/// How far a flat tile's lamp may stray from its place, in metres.
const SLOP: f32 = 1e-3;
/// How high above the floor a flat ground tile's lamps stand, in metres.
const FLAT_LAMP_HEIGHT: f32 = 0.3;

/// Why `mesh`'s lamps fail `prop`'s flat placement: each must lie inside a flat prop's box and
/// stand [`FLAT_LAMP_HEIGHT`] above its floor with finite placed coordinates, for exact and
/// stretched stunt-gen models alike.
fn flat_lamp_failures(prop: &PropOpenModel, mesh: &OpenModelMesh) -> Vec<String> {
    let id = prop.id;
    let mut failures = Vec::new();
    for &(at, _) in &mesh.fitted(prop.min, prop.max).lamps {
        if !at.iter().all(|v| v.is_finite()) {
            failures.push(format!(
                "prop {id:#06X}: flat lamp {at:?} has non-finite coordinates"
            ));
            continue;
        }
        if at[0] < prop.min[0] - SLOP
            || at[0] > prop.max[0] + SLOP
            || at[2] < prop.min[2] - SLOP
            || at[2] > prop.max[2] + SLOP
        {
            failures.push(format!(
                "prop {id:#06X}: flat lamp {at:?} outside box {:?}..{:?}",
                prop.min, prop.max
            ));
        }
        let above = at[1] - prop.min[1];
        if (above - FLAT_LAMP_HEIGHT).abs() > SLOP {
            failures.push(format!(
                "prop {id:#06X}: flat lamp {at:?} is {above} m above the floor, not {FLAT_LAMP_HEIGHT}"
            ));
        }
    }
    failures
}

pub(crate) fn stunt_gen_pack() -> PackFile {
    let source = repo_source();
    super::read_pack(&repo_assets(&source), "stunt-gen")
        .expect("the stunt-gen pack parses")
        .expect("the stunt-gen pack is committed")
}

/// Each recipe row's prop, budget and model as the loader builds it, unrecoloured.
pub(super) fn stunt_gen_models() -> Vec<(PropOpenModel, u32, OpenModelMesh)> {
    let pack = stunt_gen_pack();
    assert!(
        pack.pack.keep_orientation,
        "the stunt-gen pack declares keep_orientation"
    );
    assert!(
        pack.asset.is_empty(),
        "the stunt-gen pack holds recipe rows only"
    );
    let props = read_props(&workspace_root().join("data/open")).expect("the open props read");
    let budgets = budget_inputs();
    let models: Vec<_> = pack
        .recipe
        .iter()
        .map(|row| {
            let prop = props
                .iter()
                .find(|p| p.id == row.id)
                .unwrap_or_else(|| panic!("no open prop for id {:#06X}", row.id));
            let &(tris, placed) = budgets
                .get(&row.id)
                .unwrap_or_else(|| panic!("no tris for prop {:#06X}", row.id));
            let budget = stunt_gen::budget(tris, placed);
            let mesh = build_recipe(row, prop, budget, &MODE_13H_PALETTE, None)
                .unwrap_or_else(|e| panic!("{e}"));
            (prop.clone(), budget, mesh)
        })
        .collect();
    assert_eq!(models.len(), pack.recipe.len(), "every row built");
    assert!(!models.is_empty(), "the stunt-gen pack has no rows");
    models
}

/// Every tower, tent and gravestone row draws its painted marks whole at its own budget: the
/// decal triangles and the area they cover, in square metres.
#[test]
fn tower_tent_and_gravestone_rows_draw_every_mark_at_their_budgets() {
    const MARKS: &[(u16, usize, f32)] = &[
        (0x3F32, 4, 0.0111),
        (0x3F47, 2, 0.0046),
        (0x3F48, 10, 0.0314),
        (0x3F49, 2, 0.0021),
        (0x0471, 1, 0.7680),
        (0x0472, 1, 0.7920),
        (0x3F0E, 1, 0.2174),
        (0x4011, 7, 0.0597),
        (0x4012, 7, 0.0597),
        (0x4013, 7, 0.0597),
        (0x401D, 3, 4.9400),
        (0x4083, 1, 0.1482),
        (0x03E3, 24, 21.9858),
        (0x0409, 14, 12.0634),
        (0x04C1, 88, 64.1022),
        (0x0578, 50, 13.5426),
        (0x0579, 22, 8.2820),
        (0x0664, 8, 2.5323),
        (0x0744, 34, 24.2880),
        (0x07B8, 8, 3.0937),
        (0x4050, 50, 13.5426),
        (0x4060, 34, 0.2741),
        (0x408D, 8, 1.2535),
        (0x4092, 2, 0.1470),
    ];
    let pack = stunt_gen_pack();
    let mut drawn = Vec::new();
    for (row, (_, _, mesh)) in pack.recipe.iter().zip(stunt_gen_models()) {
        if !["tower", "tent", "gravestone"].contains(&row.recipe.as_str()) || mesh.decals == 0 {
            continue;
        }
        let area: f32 = mesh
            .triangles
            .iter()
            .skip(mesh.triangles.len() - mesh.decals)
            .map(|&(corners, _)| triangle_area(corners))
            .sum();
        drawn.push((row.id, mesh.decals, area));
    }
    let same = drawn.len() == MARKS.len()
        && drawn
            .iter()
            .zip(MARKS)
            .all(|(a, b)| a.0 == b.0 && a.1 == b.1 && (a.2 - b.2).abs() <= 0.02 * b.2);
    assert!(same, "marks changed: {drawn:04X?}");
}

fn triangle_area([a, b, c]: [[f32; 3]; 3]) -> f32 {
    let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let n = [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ];
    0.5 * (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt()
}

/// Only the far flag rows the `flag.toml` header lists lose pieces to their own budget.
#[test]
fn only_the_listed_flag_rows_lose_pieces_to_their_budget() {
    let pack = stunt_gen_pack();
    let props = read_props(&workspace_root().join("data/open")).expect("the open props read");
    let budgets = budget_inputs();
    let lose: Vec<u16> = pack
        .recipe
        .iter()
        .filter(|row| row.recipe == "flag")
        .filter(|row| {
            let prop = props.iter().find(|p| p.id == row.id).expect("a prop");
            let &(tris, placed) = budgets.get(&row.id).expect("tris");
            let drawn = |budget| {
                build_recipe(row, prop, budget, &MODE_13H_PALETTE, None)
                    .unwrap_or_else(|e| panic!("{e}"))
                    .triangles
                    .len()
            };
            drawn(stunt_gen::budget(tris, placed)) < drawn(100_000)
        })
        .map(|row| row.id)
        .collect();
    assert_eq!(
        lose,
        [0x0706, 0x0707, 0x070C, 0x0717, 0x072E, 0x072F, 0x0732],
        "{lose:04X?}"
    );
}

#[test]
fn every_stunt_gen_model_keeps_its_size_and_budget() {
    let pack = stunt_gen_pack();
    let mut failures = Vec::new();
    for (row, (prop, budget, mesh)) in pack.recipe.iter().zip(stunt_gen_models()) {
        failures.extend(stunt_gen_gate_failures(
            &prop,
            budget,
            &mesh,
            &row.size_rule(&prop),
        ));
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Every axis a row's `off_size` table declares is one the row's model misses its box on under
/// the undeclared rule, so a fixed model drops its excuse.
#[test]
fn every_off_size_is_needed() {
    let pack = stunt_gen_pack();
    let mut stale = Vec::new();
    for (row, (prop, _, mesh)) in pack.recipe.iter().zip(stunt_gen_models()) {
        let Some(name) = &row.off_size else { continue };
        let size = [0, 1, 2].map(|axis| prop.max[axis] - prop.min[axis]);
        let undeclared = SizeRule {
            off: [None; 3],
            ..row.size_rule(&prop)
        };
        let faults = size_faults(&mesh, size, &undeclared);
        for axis in (0..3).filter(|&axis| row.off[axis].is_some()) {
            let missed = faults.iter().any(|fault| {
                matches!(fault, SizeFault::Size { axis: a, .. } | SizeFault::Reach { axis: a, .. } if *a == axis)
            });
            if !missed {
                stale.push(format!(
                    "prop {:#06X} does not need off_size {name:?} along {}",
                    row.id,
                    ["x", "y", "z"][axis]
                ));
            }
        }
    }
    assert!(stale.is_empty(), "{}", stale.join("\n"));
}

/// Why `mesh`, built for `prop` within `budget`, fails the stunt-gen pack placement, grounding,
/// lamp, orientation and triangle-count gates.
pub(crate) fn stunt_gen_gate_failures(
    prop: &PropOpenModel,
    budget: u32,
    mesh: &OpenModelMesh,
    rule: &SizeRule,
) -> Vec<String> {
    let id = prop.id;
    let mut failures = Vec::new();
    let size = [0, 1, 2].map(|axis| prop.max[axis] - prop.min[axis]);
    for fault in size_faults(mesh, size, rule) {
        failures.push(format!("prop {id:#06X} in a box of {size:?}: {fault:?}"));
    }
    if prop.flat {
        failures.extend(flat_lamp_failures(prop, mesh));
    }
    let count = u32::try_from(mesh.triangles.len()).unwrap_or(u32::MAX);
    if count > budget {
        failures.push(format!(
            "prop {id:#06X} draws {count} triangles, over its {budget}"
        ));
    }
    if !mesh.keep_orientation {
        failures.push(format!("prop {id:#06X} does not keep its orientation"));
    }
    failures
}

/// The palette indices in dark-brown and olive ramps that recolour blue under the island palette.
fn blue_snap_entries() -> Vec<usize> {
    let path = workspace_root().join("data/open/palette.toml");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let palette = crate::island_features::parse_palette(&text)
        .expect("data/open/palette.toml parses")
        .expect("data/open/palette.toml defines anchors");
    let recoloured = palette.apply(&MODE_13H_PALETTE);
    let blue: Vec<usize> = (64..=75)
        .chain(100..=127)
        .filter(|&i| {
            let (r, g, b) = recoloured[i];
            b > r.max(g)
        })
        .collect();
    assert_eq!(
        blue,
        [64, 65, 100, 101, 102, 103],
        "the blue-snap dark-brown and olive entries"
    );
    blue
}

#[test]
fn every_stunt_gen_colour_is_near_the_island_palette() {
    let mut far: Vec<String> = Vec::new();
    for (prop, _, mesh) in stunt_gen_models() {
        assert_eq!(
            mesh.corner_colours.len(),
            mesh.triangles.len(),
            "prop {:#06X}",
            prop.id
        );
        let mut seen: Vec<[u8; 3]> = Vec::new();
        for corner in mesh.corner_colours.iter().flatten() {
            if seen.contains(corner) {
                continue;
            }
            seen.push(*corner);
            let distance = snap_distance(corner.map(f32::from), &MODE_13H_PALETTE);
            if distance > PALETTE_BAR {
                far.push(format!(
                    "prop {:#06X} colour #{:02x}{:02x}{:02x} is {distance} from the palette",
                    prop.id, corner[0], corner[1], corner[2]
                ));
            }
        }
    }
    assert!(far.is_empty(), "{}", far.join("\n"));
}

/// Every swatch, `bridge` recipe `footbridge`/`pier_bent` colour and `canyon`, `pole`,
/// `signboard` and `islet` recipe colour is within the palette bar and
/// snaps to a palette entry that stays in its own hue family after the island recolouring,
/// avoiding the dark-brown and olive entries that snap blue.
#[test]
fn every_swatch_is_inside_the_palette_bar_and_avoids_blue_snaps() {
    let blue = blue_snap_entries();
    let snap = island_snap();
    let mut far: Vec<String> = Vec::new();
    let mut snapped_blue: Vec<String> = Vec::new();
    for &(name, colour) in stunt_gen::colour::swatch::ALL {
        let rgb = colour.0.map(f32::from);
        // `PALETTE_BAR` is calibrated against the raw Mode 13h palette ([`TRIAL_COLOURS`]).
        let distance = snap_distance(rgb, &MODE_13H_PALETTE);
        if distance > PALETTE_BAR {
            far.push(format!("swatch {name} is {distance} from the palette"));
        }
        let index = snap_index(rgb, &snap);
        if blue.contains(&index) {
            snapped_blue.push(format!("swatch {name} snaps to blue-snap entry {index}"));
        }
    }
    let pack = stunt_gen_pack();
    for (row, (prop, _, mesh)) in pack.recipe.iter().zip(stunt_gen_models()) {
        let kind = row.params.get("kind").and_then(toml::Value::as_str);
        let bridge = row.recipe == "bridge" && matches!(kind, Some("footbridge" | "pier_bent"));
        if !bridge
            && !matches!(
                row.recipe.as_str(),
                "canyon" | "pole" | "signboard" | "islet"
            )
        {
            continue;
        }
        let mut seen: Vec<[u8; 3]> = Vec::new();
        for corner in mesh.corner_colours.iter().flatten() {
            if seen.contains(corner) {
                continue;
            }
            seen.push(*corner);
            let index = snap_index(corner.map(f32::from), &snap);
            if blue.contains(&index) {
                snapped_blue.push(format!(
                    "prop {:#06X} colour #{:02x}{:02x}{:02x} snaps to blue-snap entry {index}",
                    prop.id, corner[0], corner[1], corner[2]
                ));
            }
        }
    }
    assert!(far.is_empty(), "{}", far.join("\n"));
    assert!(snapped_blue.is_empty(), "{}", snapped_blue.join("\n"));
}

/// The `OKLab` hues, in degrees, of tan, brown and olive: red lies below them, green above.
const ROCK_HUES: std::ops::RangeInclusive<f32> = 45.0..=115.0;

/// Whether palette entry `index` draws off [`ROCK_HUES`], or as a grey, by day.
fn off_rock_hue(index: usize) -> bool {
    let (r, g, b) = island_snap()[index];
    let [_, a, b] = oklab([r, g, b].map(f32::from));
    a.hypot(b) <= GREY_CHROMA || !ROCK_HUES.contains(&b.atan2(a).to_degrees())
}

/// Every canyon colour but water, road and dam concrete, the bridge's included, is tan, brown or olive by day; the film's fades
/// apply to the recoloured entry, so this hue is the one a darkening film fades.
#[test]
fn canyon_rock_takes_a_rock_hue_by_day() {
    // A slate and a blue-grey.
    for index in [64, 157] {
        assert!(off_rock_hue(index), "entry {index} passes");
    }
    let snap = island_snap();
    let pack = stunt_gen_pack();
    let mut entries = BTreeMap::new();
    for (row, (prop, _, mesh)) in pack.recipe.iter().zip(stunt_gen_models()) {
        if row.recipe == "canyon" {
            for corner in mesh.corner_colours.iter().flatten() {
                use stunt_gen::colour::swatch::{CONCRETE, ROAD, WATER};
                if [WATER, ROAD, CONCRETE].iter().any(|c| c.0 == *corner) {
                    continue;
                }
                entries.insert(snap_index(corner.map(f32::from), &snap), prop.id);
            }
        }
    }
    assert!(!entries.is_empty(), "no canyon colours");
    let failures: Vec<String> = entries
        .iter()
        .filter(|&(&index, _)| off_rock_hue(index))
        .map(|(&index, id)| format!("prop {id:#06X}: entry {index} is off the rock hues"))
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Every vehicle `Paint` colour is inside the palette bar, avoids the blue-snap entries unless
/// it is a blue paint, and the 24 paints snap to at least 18 distinct island entries.
#[test]
fn every_vehicle_paint_is_inside_the_palette_bar_and_covers_island_entries() {
    use stunt_gen::parts::paint::Paint;

    let blue = blue_snap_entries();
    let snap = island_snap();
    let mut far: Vec<String> = Vec::new();
    let mut snapped_blue: Vec<String> = Vec::new();
    let mut snapped: Vec<(&str, usize)> = Vec::new();
    for paint in Paint::ALL {
        let name = paint.name();
        let rgb = paint.colour().0.map(f32::from);
        // `PALETTE_BAR` is calibrated against the raw Mode 13h palette ([`TRIAL_COLOURS`]).
        let distance = snap_distance(rgb, &MODE_13H_PALETTE);
        if distance > PALETTE_BAR {
            far.push(format!("paint {name} is {distance} from the palette"));
        }
        let index = snap_index(rgb, &snap);
        let blue_allowed = matches!(
            paint,
            Paint::Blue | Paint::Slate | Paint::Navy | Paint::NavyGrey
        );
        if blue.contains(&index) && !blue_allowed {
            snapped_blue.push(format!("paint {name} snaps to blue-snap entry {index}"));
        }
        snapped.push((name, index));
    }
    assert!(far.is_empty(), "{}", far.join("\n"));
    assert!(snapped_blue.is_empty(), "{}", snapped_blue.join("\n"));
    let mut colliding: Vec<String> = Vec::new();
    for (i, &(a, ia)) in snapped.iter().enumerate() {
        for &(b, ib) in &snapped[i + 1..] {
            if ia == ib {
                colliding.push(format!("{a} and {b} both snap to entry {ia}"));
            }
        }
    }
    let distinct: Vec<usize> = snapped.iter().map(|&(_, i)| i).collect();
    let distinct_count = distinct
        .iter()
        .collect::<std::collections::HashSet<_>>()
        .len();
    assert!(
        distinct_count >= 18,
        "the paints snap to {distinct_count} distinct island entries, under 18: {}",
        colliding.join(", ")
    );
}

/// The pack's models hold at most 1.6 million triangles together.
#[test]
fn the_stunt_gen_pack_holds_at_most_1_6m_triangles() {
    let total: usize = stunt_gen_models()
        .iter()
        .map(|(_, _, m)| m.triangles.len())
        .sum();
    assert!(
        total <= 1_600_000,
        "the stunt-gen pack's models hold {total} triangles"
    );
}

#[test]
fn every_stunt_gen_model_builds_the_same_twice() {
    let first = stunt_gen_models();
    let second = stunt_gen_models();
    for ((prop, _, a), (_, _, b)) in first.iter().zip(&second) {
        assert_eq!(a, b, "prop {:#06X}", prop.id);
    }
}

/// The flat-lamp gate checks exact-bounds and stretch-built meshes alike, reporting a lamp
/// outside the box, off the floor height, or with non-finite placed coordinates in either fit
/// mode. The exact vertex gate also rejects non-finite coordinates.
#[test]
fn flat_pack_gates_check_lamps_and_exact_vertices() {
    let prop = PropOpenModel {
        id: 0x1234,
        min: [0.0, 2.0, 0.0],
        max: [4.0, 2.0, 3.0],
        class: stunt_core::world::PropClass::Other,
        solid: false,
        pass_through: false,
        hide_inside: None,
        flat: true,
        sprite: false,
        mesh: None,
        colour: None,
        dressing: None,
        scatter: None,
    };
    let mesh = |exact_bounds: bool, lamp: [f32; 3]| OpenModelMesh {
        triangles: vec![
            ([[-2.0, 0.0, -1.5], [2.0, 0.0, -1.5], [2.0, 0.0, 1.5]], 10),
            ([[-2.0, 0.0, -1.5], [2.0, 0.0, 1.5], [-2.0, 0.0, 1.5]], 10),
        ],
        lamps: vec![(lamp, 219)],
        exact_bounds,
        keep_orientation: true,
        ..OpenModelMesh::default()
    };
    for exact_bounds in [true, false] {
        let good = flat_lamp_failures(&prop, &mesh(exact_bounds, [1.0, 0.3, 0.5]));
        assert!(good.is_empty(), "exact_bounds {exact_bounds}: {good:?}");
        for bad in [
            [5.0, 0.3, 0.5],
            [1.0, 0.1, 0.5],
            [f32::NAN, 0.3, 0.5],
            [1.0, f32::NAN, 0.5],
            [1.0, 0.3, f32::INFINITY],
        ] {
            assert!(
                !flat_lamp_failures(&prop, &mesh(exact_bounds, bad)).is_empty(),
                "exact_bounds {exact_bounds}, lamp {bad:?} must fail"
            );
        }
    }
    for axis in 0..3 {
        let mut bad_vertex = mesh(true, [1.0, 0.3, 0.5]);
        bad_vertex.triangles[0].0[0][axis] = f32::NAN;
        assert!(
            stunt_gen_gate_failures(
                &prop,
                2,
                &bad_vertex,
                &SizeRule {
                    flat: true,
                    ..SizeRule::default()
                }
            )
            .iter()
            .any(|message| message.contains("NonFinite")),
            "a NaN vertex coordinate on axis {axis} must fail"
        );
    }
}

/// The palette entries the modern look draws as rippling water on a level prop face of no
/// ground kind: the shader's `WATER_RAMP_FIRST..=WATER_RAMP_LAST` (`water_index`,
/// `mode13h.wgsl`).
const WATER_RAMP: std::ops::RangeInclusive<usize> = 136..=143;
/// The least `|normal.y|` that makes a prop face level enough to draw as water: the shader's
/// `WATER_LEVEL_COS`.
const WATER_LEVEL_COS: f32 = 0.95;

/// The committed island palette (`data/open/palette.toml`).
fn island_palette() -> IslandPalette {
    let path = workspace_root().join("data/open/palette.toml");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    crate::island_features::parse_palette(&text)
        .expect("data/open/palette.toml parses")
        .expect("data/open/palette.toml defines anchors")
}

/// The island-recoloured snap palette the loader snaps pack models against
/// (`island_features.rs`): the island palette applied to the mode 13h palette.
fn island_snap() -> [(u8, u8, u8); 256] {
    island_palette().apply(&MODE_13H_PALETTE)
}

/// The pack's models built as the loader builds them, snapped to the island palette and fitted
/// to their boxes.
fn stunt_gen_island_models() -> Vec<(PropOpenModel, OpenModelMesh)> {
    let pack = stunt_gen_pack();
    let props = read_props(&workspace_root().join("data/open")).expect("the open props read");
    let budgets = budget_inputs();
    let snap = island_snap();
    pack.recipe
        .iter()
        .map(|row| {
            let prop = props
                .iter()
                .find(|p| p.id == row.id)
                .unwrap_or_else(|| panic!("no open prop for id {:#06X}", row.id));
            let &(tris, placed) = budgets
                .get(&row.id)
                .unwrap_or_else(|| panic!("no tris for prop {:#06X}", row.id));
            let budget = stunt_gen::budget(tris, placed);
            let mesh = build_recipe(row, prop, budget, &snap, None)
                .unwrap_or_else(|e| panic!("{e}"))
                .fitted(prop.min, prop.max);
            (prop.clone(), mesh)
        })
        .collect()
}

/// The harbour tile `0x02AA` lays water under the piers that stand on it (#3638): without it the
/// grey city ground shows there. Points are metres from the tile's placement, chosen beside the
/// piers and in the open basin, with one on the spit.
#[test]
fn the_harbour_tile_lays_water_under_its_piers() {
    use stunt_gen::colour::swatch::{GRASS, SEA};
    let models = stunt_gen_island_models();
    let (prop, mesh) = models
        .iter()
        .find(|(prop, _)| prop.id == 0x02AA)
        .expect("the harbour tile has a stunt-gen row");
    let colour_at = |x: f32, z: f32| {
        mesh.triangles
            .iter()
            .zip(&mesh.corner_colours)
            .find(|((corners, _), _)| {
                let side = |a: [f32; 3], b: [f32; 3]| {
                    (b[0] - a[0]) * (z - a[2]) - (b[2] - a[2]) * (x - a[0])
                };
                let [a, b, c] = *corners;
                let sides = [side(a, b), side(b, c), side(c, a)];
                sides.iter().all(|&s| s > 0.0) || sides.iter().all(|&s| s < 0.0)
            })
            .map(|(_, colours)| colours[0])
    };
    for [x, z] in [
        [-320.0, -190.0],
        [-300.0, -140.0],
        [-250.0, -140.0],
        [-160.0, -180.0],
        [-110.0, -230.0],
        [-50.0, -250.0],
        [-100.0, 0.0],
    ] {
        assert_eq!(
            colour_at(x, z),
            Some(SEA.0),
            "{:#06X} at ({x}, {z})",
            prop.id
        );
    }
    assert_eq!(colour_at(330.0, -200.0), Some(GRASS.0), "the spit");
}

/// No level face of a stunt-gen model draws as rippling water in the modern look unless its
/// recipe marks it `Water`: a blue (or other) colour that snaps into the water ramp stays on
/// walls, slopes and faces of another ground kind. Only `swatch::WATER` and `swatch::SEA` faces
/// are marked.
#[test]
fn no_level_stunt_gen_face_draws_as_water_unmarked() {
    let waters = [
        stunt_gen::colour::swatch::WATER.0,
        stunt_gen::colour::swatch::SEA.0,
    ];
    let mut offending: Vec<String> = Vec::new();
    let mut marked = 0;
    for (prop, mesh) in stunt_gen_island_models() {
        let kinds: Vec<GroundKind> = mesh.materials.slots().map(|m| m.ground).collect();
        let mut unmarked = false;
        for (i, (tri, index)) in mesh.triangles.iter().enumerate() {
            let kind = kinds[usize::from(mesh.material_slot(i))];
            if kind == GroundKind::Water {
                marked += 1;
                assert!(
                    mesh.corner_colours
                        .get(i)
                        .is_some_and(|corners| corners.iter().all(|c| waters.contains(c))),
                    "{:#06X}: face {i} is marked water but painted neither WATER nor SEA",
                    prop.id
                );
            }
            let normal = stunt_gen::solid::unit(stunt_gen::solid::facet(*tri));
            unmarked |= kind == GroundKind::ByColour
                && normal[1].abs() > WATER_LEVEL_COS
                && WATER_RAMP.contains(&usize::from(*index));
        }
        if unmarked {
            offending.push(format!("{:#06X}", prop.id));
        }
    }
    assert!(
        offending.is_empty(),
        "level faces draw as water in props {}: mark them with `Model::ground` (`Water` for \
         water, `Plain` for paint)",
        offending.join(", ")
    );
    assert!(marked > 0, "no face is marked water");
}

/// No flat tile keeps a hairline, the sliver under a millimetre wide that cuts along nearly
/// the same line leave behind and that draws as a crack.
#[test]
fn no_flat_tile_keeps_a_hairline() {
    let mut offending: Vec<String> = Vec::new();
    for (row, (prop, _, mesh)) in stunt_gen_pack().recipe.iter().zip(stunt_gen_models()) {
        if row.recipe != "flat_tile" {
            continue;
        }
        let hairline = mesh.triangles.iter().any(|(tri, _)| {
            let longest = (0..3)
                .map(|i| {
                    let (a, b) = (tri[i], tri[(i + 1) % 3]);
                    (0..3).map(|k| (b[k] - a[k]).powi(2)).sum::<f32>().sqrt()
                })
                .fold(0.0, f32::max);
            let twice_area = stunt_gen::solid::facet(*tri)
                .iter()
                .map(|n| n * n)
                .sum::<f32>()
                .sqrt();
            twice_area / longest < 0.001
        });
        if hairline {
            offending.push(format!("{:#06X}", prop.id));
        }
    }
    assert!(
        offending.is_empty(),
        "hairline triangles in props {}: paint them with `Canvas::min_width`",
        offending.join(", ")
    );
}

/// The ground kinds each recipe's rows carry between them (#2936); a recipe with no line marks
/// no grass, sand or tarmac.
const GROUND_BY_RECIPE: &[(&str, &[GroundKind])] = {
    use GroundKind::{Grass, Sand, Tarmac};
    &[
        ("bridge", &[Grass, Tarmac]),
        ("building", &[Grass, Sand, Tarmac]),
        ("canal", &[Grass, Sand, Tarmac]),
        ("canyon", &[Sand, Tarmac]),
        ("channel", &[Grass]),
        ("crag", &[Grass]),
        ("flat_tile", &[Grass, Sand, Tarmac]),
        ("grounds", &[Grass, Sand, Tarmac]),
        ("hill", &[Grass, Sand, Tarmac]),
        ("interchange", &[Grass, Tarmac]),
        ("islet", &[Grass]),
        ("landmark", &[Grass, Sand, Tarmac]),
        ("playground", &[Grass, Sand]),
        ("ramp", &[Grass, Sand, Tarmac]),
        ("set_piece", &[Tarmac]),
        ("signboard", &[Grass]),
        ("stadium", &[Grass, Sand, Tarmac]),
        ("suspension_bridge", &[Tarmac]),
        ("tower", &[Tarmac]),
        ("town_block", &[Grass, Tarmac]),
        ("tree", &[Grass, Sand]),
        ("wall", &[Grass, Sand]),
    ]
};

#[test]
fn each_recipe_marks_the_ground_it_paints_and_no_other_recipe_marks_any() {
    let mut found: BTreeMap<String, Vec<GroundKind>> = BTreeMap::default();
    let asphalt = stunt_gen::colour::swatch::ASPHALT.0;
    for (row, (prop, _, mesh)) in stunt_gen_pack().recipe.iter().zip(stunt_gen_models()) {
        let slots: Vec<GroundKind> = mesh.materials.slots().map(|m| m.ground).collect();
        for i in 0..mesh.triangles.len() {
            let kind = slots[usize::from(mesh.material_slot(i))];
            if matches!(
                kind,
                GroundKind::Grass | GroundKind::Sand | GroundKind::Tarmac
            ) {
                // The cable interchange's slung cable is painted asphalt.
                assert!(
                    prop.id != 0x044F || mesh.corner_colours.get(i).is_none_or(|c| c[0] != asphalt),
                    "0x044F: the cable is marked"
                );
                let kinds = found.entry(row.recipe.clone()).or_default();
                if !kinds.contains(&kind) {
                    kinds.push(kind);
                }
            }
        }
    }
    for kinds in found.values_mut() {
        kinds.sort_by_key(|&k| k as u8);
    }
    let want = GROUND_BY_RECIPE
        .iter()
        .map(|&(recipe, kinds)| (recipe.to_owned(), kinds.to_vec()))
        .collect();
    assert_eq!(found, want);
}

/// Roads that join one another are one grey (#3723): every tarmac face of these recipes' rows,
/// decal markings aside, is [`swatch::ROAD`](stunt_gen::colour::swatch::ROAD). It sees only
/// faces already marked as tarmac, so a road left unmarked passes.
#[test]
fn joining_roads_share_one_grey() {
    const RECIPES: [&str; 4] = ["bridge", "interchange", "ramp", "suspension_bridge"];
    let road = stunt_gen::colour::swatch::ROAD.0;
    let mut checked = BTreeSet::new();
    let mut odd = BTreeSet::new();
    for (row, (prop, _, mesh)) in stunt_gen_pack().recipe.iter().zip(stunt_gen_models()) {
        let Some(&recipe) = RECIPES.iter().find(|&&r| r == row.recipe) else {
            continue;
        };
        let slots: Vec<GroundKind> = mesh.materials.slots().map(|m| m.ground).collect();
        for i in 0..mesh.triangles.len() - mesh.decals {
            if slots[usize::from(mesh.material_slot(i))] != GroundKind::Tarmac {
                continue;
            }
            checked.insert(recipe);
            if mesh.corner_colours.get(i) != Some(&[road; 3]) {
                odd.insert((prop.id, mesh.corner_colours.get(i).copied()));
            }
        }
    }
    assert_eq!(checked, BTreeSet::from(RECIPES));
    assert!(odd.is_empty(), "tarmac in another colour: {odd:04X?}");
}

/// Windows are opt-in (#2857): only the `building` recipe marks faces for them, and only upright
/// ones, which are all the modern look draws them on.
#[test]
fn only_upright_building_faces_ask_for_windows() {
    let pack = stunt_gen_pack();
    let (mut panes, mut grids) = (0, 0);
    for (row, (prop, mesh)) in pack.recipe.iter().zip(stunt_gen_island_models()) {
        assert_eq!(row.id, prop.id, "one model per row, in row order");
        let windows: Vec<WindowMode> = mesh.materials.slots().map(|m| m.window).collect();
        for (i, (tri, _)) in mesh.triangles.iter().enumerate() {
            let window = windows[usize::from(mesh.material_slot(i))];
            match window {
                WindowMode::None => continue,
                WindowMode::Grid => grids += 1,
                WindowMode::Glass => panes += 1,
            }
            assert_eq!(
                row.recipe, "building",
                "{:#06X}: {window:?} windows",
                prop.id
            );
            let normal = stunt_gen::solid::unit(stunt_gen::solid::facet(*tri));
            assert!(
                normal[1].abs() <= stunt_gen::model::UPRIGHT_COS,
                "{:#06X}: {window:?} windows on a face with normal {normal:?}",
                prop.id
            );
        }
    }
    assert!(
        panes > 0 && grids > 0,
        "{panes} pane, {grids} grid triangles"
    );
}

/// The kinds that name a sheen (#3208), with every sheen their civilian rows name between them.
/// Farm and wooden vehicles, olive (military) rows, freight cars and coaches stay matt; a
/// plane's canopy glass is sheened whatever its paint.
const SHEEN_KINDS: &[(&str, &[Sheen])] = {
    const GLASS: &[Sheen] = &[Sheen::Glass];
    const ALL: &[Sheen] = &[Sheen::Metal, Sheen::Glass, Sheen::Paint];
    &[
        ("helicopter/black_hawk", GLASS),
        ("helicopter/scout", GLASS),
        ("helicopter/tandem", GLASS),
        ("plane/", GLASS),
        ("vehicle/bus", ALL),
        ("vehicle/dragster", ALL),
        ("vehicle/food_truck", ALL),
        ("vehicle/formula", ALL),
        ("vehicle/garbage_truck", ALL),
        ("vehicle/limo", ALL),
        ("vehicle/monster_truck", ALL),
        ("vehicle/motorcycle", &[Sheen::Metal, Sheen::Paint]),
        ("vehicle/motorhome", ALL),
        ("vehicle/pickup", ALL),
        ("vehicle/sedan", ALL),
        ("vehicle/semi", ALL),
        ("vehicle/sports", ALL),
        ("vehicle/step_van", ALL),
        ("vehicle/street_sweeper", &[Sheen::Glass, Sheen::Paint]),
        ("vehicle/supercar", ALL),
        ("vehicle/tow_truck", ALL),
        ("vehicle/truck", ALL),
        ("vehicle/van", ALL),
        ("vehicle/wagon", ALL),
    ]
};

/// Sheen is opt-in (#3152): only the listed kinds name one, an olive (military) row names none
/// (planes aside, whose glass is sheened),
/// and no night-lit face has one.
#[test]
fn only_the_listed_kinds_name_a_sheen() {
    let mut found: BTreeMap<String, BTreeSet<u8>> = BTreeMap::new();
    for (row, (prop, mesh)) in stunt_gen_pack()
        .recipe
        .iter()
        .zip(stunt_gen_island_models())
    {
        let text = |key: &str| row.params.get(key).and_then(toml::Value::as_str);
        let slots: Vec<Sheen> = mesh.materials.slots().map(|m| m.sheen).collect();
        for (i, (_, paint)) in mesh.triangles.iter().enumerate() {
            let sheen = slots[usize::from(mesh.material_slot(i))];
            if sheen == Sheen::Matt {
                continue;
            }
            assert!(
                !NIGHT_FACE_ENTRIES.contains(paint),
                "{:#06X}: a night-lit face has a sheen",
                prop.id
            );
            assert_ne!(
                text("paint"),
                Some("olive"),
                "{:#06X}: a military row has a sheen",
                prop.id
            );
            let kind = format!("{}/{}", row.recipe, text("kind").unwrap_or_default());
            found.entry(kind).or_default().insert(sheen as u8);
        }
    }
    let want: BTreeMap<String, BTreeSet<u8>> = SHEEN_KINDS
        .iter()
        .map(|&(kind, sheens)| {
            (
                kind.to_owned(),
                sheens.iter().map(|&sheen| sheen as u8).collect(),
            )
        })
        .collect();
    assert_eq!(found, want);
}

/// The patrol sedan is marked before its light bar and lamps, which share its paints.
#[test]
fn the_patrol_sedans_light_bar_and_lamps_stay_matt() {
    let lenses = [
        stunt_gen::colour::swatch::RED.0,
        stunt_gen::colour::swatch::BLUE.0,
    ];
    let (_, _, mesh) = stunt_gen_models()
        .into_iter()
        .find(|(prop, _, _)| prop.id == 0x4142)
        .expect("the patrol sedan");
    let heights = || mesh.triangles.iter().flat_map(|(c, _)| c.map(|p| p[1]));
    let floor = heights().fold(f32::MAX, f32::min);
    let top = heights().fold(f32::MIN, f32::max);
    // Only the light bar rises past 0.92 of the height; the roof panel ends below it.
    let above_roof = floor + 0.92 * (top - floor);
    let slots: Vec<Sheen> = mesh.materials.slots().map(|m| m.sheen).collect();
    let (mut bar, mut lens) = (0, 0);
    for (i, (tri, _)) in mesh.triangles.iter().enumerate() {
        let is_lens = mesh
            .corner_colours
            .get(i)
            .is_some_and(|c| lenses.contains(&c[0]));
        let is_bar = tri.iter().all(|p| p[1] >= above_roof);
        if is_lens || is_bar {
            assert_eq!(slots[usize::from(mesh.material_slot(i))], Sheen::Matt);
        }
        lens += usize::from(is_lens);
        bar += usize::from(is_bar);
    }
    assert!(bar > 0 && lens > 0, "{bar} bar and {lens} lens triangles");
}

/// Swatches too grey to keep a hue (`OKLab` chroma up to `GREY_CHROMA`) draw as greys that differ
/// only in lightness, so each distinct value must snap to its own entry.
#[test]
fn near_grey_swatches_draw_distinct_greys() {
    let snap = island_snap();
    let greys: Vec<(&str, stunt_gen::colour::Colour, usize)> = stunt_gen::colour::swatch::ALL
        .iter()
        .filter(|(_, c)| {
            let [_, a, b] = oklab(c.0.map(f32::from));
            a.hypot(b) <= GREY_CHROMA
        })
        .map(|&(name, c)| (name, c, snap_index(c.0.map(f32::from), &snap)))
        .collect();
    assert!(!greys.is_empty(), "no near-grey swatches");
    let mut clashes: Vec<String> = Vec::new();
    for (i, &(a, ca, ia)) in greys.iter().enumerate() {
        for &(b, cb, ib) in &greys[i + 1..] {
            if ca != cb && ia == ib {
                clashes.push(format!("{a} and {b} both snap to entry {ia}"));
            }
        }
    }
    assert!(clashes.is_empty(), "{}", clashes.join("\n"));
}

/// `TRUNK`, `FOLIAGE`, `FOLIAGE_DARK` and `FOLIAGE_OLIVE` snap under the island palette to
/// distinct entries outside [`blue_snap_entries`], each staying in its swatch's hue family.
#[test]
fn trunk_and_foliage_swatches_snap_distinct_in_hue_family() {
    let snap = island_snap();
    let blue = blue_snap_entries();
    let swatches = [
        ("TRUNK", stunt_gen::colour::swatch::TRUNK, true),
        ("FOLIAGE", stunt_gen::colour::swatch::FOLIAGE, false),
        (
            "FOLIAGE_DARK",
            stunt_gen::colour::swatch::FOLIAGE_DARK,
            false,
        ),
        (
            "FOLIAGE_OLIVE",
            stunt_gen::colour::swatch::FOLIAGE_OLIVE,
            false,
        ),
    ];
    let mut snapped: Vec<(&str, usize, (u8, u8, u8))> = Vec::new();
    let mut failures: Vec<String> = Vec::new();
    for (name, colour, is_brown) in swatches {
        let index = snap_index(colour.0.map(f32::from), &snap);
        let (r, g, b) = snap[index];
        if blue.contains(&index) {
            failures.push(format!(
                "{name} snaps to blue-snap entry {index} ({r},{g},{b})"
            ));
        }
        let in_family = if is_brown {
            r > g && g >= b
        } else {
            g > r && g > b
        };
        if !in_family {
            failures.push(format!(
                "{name} snaps to entry {index} ({r},{g},{b}), outside its hue family"
            ));
        }
        snapped.push((name, index, (r, g, b)));
    }
    for (i, &(a, ia, _)) in snapped.iter().enumerate() {
        for &(b, ib, _) in &snapped[i + 1..] {
            if ia == ib {
                failures.push(format!("{a} and {b} both snap to entry {ia}"));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Prints each stunt-gen row's id and a hash of its built model, to compare before and after a
/// colour swap that must change no model:
/// `cargo test -p stunt-scene --lib print_stunt_gen_pack_digests -- --ignored --nocapture`.
#[test]
#[ignore = "prints digests for a before/after comparison"]
fn print_stunt_gen_pack_digests() {
    for (prop, _, mesh) in stunt_gen_models() {
        let hash = format!("{mesh:?}")
            .bytes()
            .fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
                (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
            });
        println!("{:#06X} {hash:016x}", prop.id);
    }
}

/// `(id, x share, z share, height)` of a bare point on each ship's main deck or pad, in metres above the
/// lowest point of its box.
const MAIN_DECKS: [(u16, f32, f32, f32); 36] = [
    // The two helicopter pads.
    (0x3E25, 0.488, 0.205, 1.59),
    (0x3E44, 0.488, 0.205, 4.23),
    (0x3E03, 0.613, 0.465, 15.57),
    (0x3E04, 0.463, 0.485, 12.02),
    (0x3E06, 0.513, 0.195, 4.56),
    (0x3E0E, 0.488, 0.245, 2.26),
    (0x3E19, 0.488, 0.415, 1.07),
    (0x3E25, 0.488, 0.425, 1.38),
    (0x3E26, 0.488, 0.435, 1.05),
    (0x3E3C, 0.488, 0.495, 0.92),
    (0x3E42, 0.513, 0.245, 3.64),
    (0x3E43, 0.513, 0.245, 3.64),
    (0x3E44, 0.513, 0.095, 3.75),
    (0x3E45, 0.588, 0.315, 0.24),
    (0x3E48, 0.738, 0.165, 2.07),
    (0x3E4A, 0.488, 0.405, 1.15),
    (0x3E4C, 0.488, 0.245, 1.79),
    (0x3E50, 0.538, 0.485, 10.27),
    (0x3E53, 0.488, 0.245, 3.32),
    (0x3E54, 0.488, 0.245, 3.32),
    (0x4114, 0.488, 0.485, 5.01),
    (0x4115, 0.488, 0.485, 5.01),
    (0x4116, 0.488, 0.415, 5.01),
    (0x4117, 0.488, 0.485, 5.01),
    (0x4132, 0.488, 0.535, 0.51),
    (0x413B, 0.488, 0.855, 11.41),
    (0x413C, 0.563, 0.465, 6.76),
    (0x413E, 0.138, 0.505, 0.65),
    (0x4141, 0.513, 0.495, 5.57),
    (0x414C, 0.488, 0.455, 0.29),
    (0x414D, 0.513, 0.525, 0.32),
    (0x414E, 0.488, 0.485, 0.39),
    (0x4153, 0.488, 0.525, 0.70),
    (0x4154, 0.488, 0.595, 0.39),
    (0x415F, 0.488, 0.445, 0.61),
    (0x4162, 0.488, 0.405, 0.55),
];

/// Films stand aircraft, people and cargo on ships, so a deck that moves leaves them floating or
/// sunk.
#[test]
fn ship_decks_keep_the_heights_films_stand_props_on() {
    let models = stunt_gen_models();
    let mut moved = Vec::new();
    for (id, x, z, want) in MAIN_DECKS {
        let (prop, _, mesh) = models.iter().find(|m| m.0.id == id).expect("the ship");
        let size = [0, 1, 2].map(|axis| prop.max[axis] - prop.min[axis]);
        let point = [(x - 0.5) * size[0], (z - 0.5) * size[2]];
        let deck = mesh
            .triangles
            .iter()
            .filter_map(|&(corners, _)| height_at(corners, point))
            .fold(f32::NEG_INFINITY, f32::max);
        if (deck - want).abs() > 0.015 {
            moved.push(format!("{id:#06X}: deck at {deck:.3} m, not {want:.2} m"));
        }
    }
    assert!(moved.is_empty(), "{}", moved.join("\n"));
}

/// The height of the triangle over the ground point `[x, z]`, if it covers it.
fn height_at([a, b, c]: [[f32; 3]; 3], [x, z]: [f32; 2]) -> Option<f32> {
    let area = (b[2] - c[2]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[2] - c[2]);
    if area.abs() < 1e-9 {
        return None;
    }
    let u = ((b[2] - c[2]) * (x - c[0]) + (c[0] - b[0]) * (z - c[2])) / area;
    let v = ((c[2] - a[2]) * (x - c[0]) + (a[0] - c[0]) * (z - c[2])) / area;
    let w = 1.0 - u - v;
    (u >= 0.0 && v >= 0.0 && w >= 0.0).then_some(u * a[1] + v * b[1] + w * c[1])
}
