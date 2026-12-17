//! Gates on the committed stunt-gen pack (`data/open/packs/stunt-gen.toml`, #2449): each row's model as
//! the loader builds it fills its prop's box at stretch one, stands on the ground, keeps within
//! its `shapes.csv` triangle budget and near the island palette, and builds the same twice; the
//! sand3d pack's gates ([`super::sand3d_gates`]) mirrored for recipes.

use super::sand3d_gates::{PALETTE_BAR, budget_inputs, extent};
use crate::prop_assets::{PackFile, build_recipe, parse_pack, snap_distance, snap_index};
use crate::test_support::{read_props, workspace_root};
use stunt_core::contracts::MODE_13H_PALETTE;
use stunt_core::world::{OpenModelMesh, PropOpenModel};

/// How far a stunt-gen model may stray outside its local box, in metres.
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

fn stunt_gen_pack() -> PackFile {
    let path = workspace_root().join("data/open/packs/stunt-gen.toml");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    parse_pack(&text).expect("the stunt-gen pack parses")
}

/// Each recipe row's prop, budget and model as the loader builds it, unrecoloured.
fn stunt_gen_models() -> Vec<(PropOpenModel, u32, OpenModelMesh)> {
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
            let &(tris, near) = budgets
                .get(&row.id)
                .unwrap_or_else(|| panic!("no tris for prop {:#06X}", row.id));
            let budget = stunt_gen::budget(tris, near);
            let mesh = build_recipe(row, prop, budget, &MODE_13H_PALETTE, None)
                .unwrap_or_else(|e| panic!("{e}"));
            (prop.clone(), budget, mesh)
        })
        .collect();
    assert_eq!(models.len(), pack.recipe.len(), "every row built");
    assert!(!models.is_empty(), "the stunt-gen pack has no rows");
    models
}

#[test]
fn every_stunt_gen_model_fills_its_box_on_the_ground_within_budget() {
    for (prop, budget, mesh) in stunt_gen_models() {
        let failures = stunt_gen_gate_failures(&prop, budget, &mesh);
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }
}

/// Why `mesh`, built for `prop` within `budget`, fails the stunt-gen pack placement, grounding,
/// lamp, orientation and triangle-count gates.
pub(crate) fn stunt_gen_gate_failures(
    prop: &PropOpenModel,
    budget: u32,
    mesh: &OpenModelMesh,
) -> Vec<String> {
    let id = prop.id;
    let mut failures = Vec::new();
    let (lo, hi) = extent(mesh);
    if mesh.exact_bounds {
        let size = [0, 1, 2].map(|axis| prop.max[axis] - prop.min[axis]);
        let [width, height, length] = size;
        // `build_recipe` hands back unplaced local floor-centred metres; an odd yaw swaps
        // the local horizontal extents in the destination box.
        let turns = mesh.yaw_quarters % 4;
        let (local_width, local_length) = if turns % 2 == 1 {
            (length, width)
        } else {
            (width, length)
        };
        for (tri, _) in &mesh.triangles {
            for p in tri {
                if !p.iter().all(|v| v.is_finite()) {
                    failures.push(format!(
                        "prop {id:#06X}: vertex {p:?} has non-finite coordinates"
                    ));
                    continue;
                }
                if p[0].abs() > local_width * 0.5 + SLOP || p[2].abs() > local_length * 0.5 + SLOP {
                    failures.push(format!(
                        "prop {id:#06X}: vertex {p:?} outside exact local box {local_width} x {local_length}"
                    ));
                }
                if p[1] < -SLOP || p[1] > height + SLOP {
                    failures.push(format!(
                        "prop {id:#06X}: vertex {p:?} outside exact height 0..{height}"
                    ));
                }
            }
        }
    } else {
        for axis in 0..3 {
            let want = prop.max[axis] - prop.min[axis];
            if axis == 1 && prop.flat && want == 0.0 {
                if (hi[1] - lo[1]).abs() > SLOP {
                    failures.push(format!(
                        "prop {id:#06X}: flat mesh has y extent {}",
                        hi[1] - lo[1]
                    ));
                }
                continue;
            }
            let own = hi[axis] - lo[axis];
            if (own - want).abs() > want * 0.01 {
                failures.push(format!(
                    "prop {id:#06X} axis {axis}: mesh size {own} vs box size {want}"
                ));
            }
        }
    }
    if prop.flat {
        failures.extend(flat_lamp_failures(prop, mesh));
    }
    if lo[1].abs() > 0.001 {
        failures.push(format!("prop {id:#06X} has least y {}", lo[1]));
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

/// Every swatch and `bridge` recipe `footbridge`/`pier_bent` colour is within the palette bar and
/// snaps to a palette entry that stays in its own hue family after the island recolouring,
/// avoiding the dark-brown and olive entries that snap blue.
#[test]
fn every_swatch_is_inside_the_palette_bar_and_avoids_blue_snaps() {
    let blue = blue_snap_entries();
    let mut far: Vec<String> = Vec::new();
    let mut snapped_blue: Vec<String> = Vec::new();
    for &(name, colour) in stunt_gen::colour::swatch::ALL {
        let rgb = colour.0.map(f32::from);
        let distance = snap_distance(rgb, &MODE_13H_PALETTE);
        if distance > PALETTE_BAR {
            far.push(format!("swatch {name} is {distance} from the palette"));
        }
        let index = snap_index(rgb, &MODE_13H_PALETTE);
        if blue.contains(&index) {
            snapped_blue.push(format!("swatch {name} snaps to blue-snap entry {index}"));
        }
    }
    let pack = stunt_gen_pack();
    for (row, (prop, _, mesh)) in pack.recipe.iter().zip(stunt_gen_models()) {
        let kind = row.params.get("kind").and_then(toml::Value::as_str);
        if row.recipe != "bridge" || !matches!(kind, Some("footbridge") | Some("pier_bent")) {
            continue;
        }
        let mut seen: Vec<[u8; 3]> = Vec::new();
        for corner in mesh.corner_colours.iter().flatten() {
            if seen.contains(corner) {
                continue;
            }
            seen.push(*corner);
            let index = snap_index(corner.map(f32::from), &MODE_13H_PALETTE);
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

/// The pack's models hold at most 1.6 million triangles together, as the sand3d pack's must.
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
        flat: true,
        sprite: false,
        plane: None,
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
            stunt_gen_gate_failures(&prop, 2, &bad_vertex)
                .iter()
                .any(|message| message.contains("vertex") && message.contains("non-finite")),
            "a NaN vertex coordinate on axis {axis} must fail"
        );
    }
}
