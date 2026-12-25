//! Gates on every open-model row's orientation (#2511): once its mesh is turned as its box fit
//! turns it, a Stretch row's longer horizontal side lies along the box's longer one, and an
//! Exact row meets the size rule of `stunt_gen::fit` under its own yaw. Each pack is loaded alone, so a row that
//! loses to another pack in the default order is still checked.
//! Generated meshes whose horizontal sides are tied in a long box are listed in `data/open/rules/square-meshes.toml`,
//! which can only shrink.

use super::pack_names;
use super::stunt_gen_gates::stunt_gen_pack;
use crate::island_features::load_open_models;
use crate::test_support::{repo_assets, repo_source, workspace_root};
use std::collections::{BTreeMap, BTreeSet};
use stunt_core::world::{OpenModelMesh, PropClass, PropOpenModel};
use stunt_gen::fit::{SizeRule, size_faults};

/// Two sides within this share of the longer are tied.
const TIE: f32 = 0.0005;
/// A box at least this many times as long as wide is a long box.
const LONG_BOX: f32 = 1.5;
/// The committed generator names of tied meshes in long boxes, under `names`.
const TIES: &str = include_str!("../../../../data/open/rules/square-meshes.toml");

/// A mesh's horizontal sides `(x, z)`, before any turn.
fn horizontal_sides(mesh: &OpenModelMesh) -> Option<(f32, f32)> {
    let mut lo = [f32::INFINITY; 2];
    let mut hi = [f32::NEG_INFINITY; 2];
    for (corners, _) in &mesh.triangles {
        for p in corners {
            for (i, axis) in [0, 2].into_iter().enumerate() {
                lo[i] = lo[i].min(p[axis]);
                hi[i] = hi[i].max(p[axis]);
            }
        }
    }
    (lo[0] <= hi[0]).then(|| (hi[0] - lo[0], hi[1] - lo[1]))
}

/// Whether `a` and `b` are tied: within `TIE` of the longer.
fn tied(a: f32, b: f32) -> bool {
    (a - b).abs() <= TIE * a.max(b)
}

/// A box's horizontal sides `(x, z)`.
fn box_sides(p: &PropOpenModel) -> (f32, f32) {
    (p.max[0] - p.min[0], p.max[2] - p.min[2])
}

/// Each generated row's generator name by its id, from `data/open/props/*.toml`.
fn generator_names() -> BTreeMap<u16, String> {
    let dir = workspace_root().join("data/open/props");
    let mut names = BTreeMap::new();
    for entry in std::fs::read_dir(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())) {
        let path = entry.expect("a props entry").path();
        if path.extension().is_none_or(|x| x != "toml") {
            continue;
        }
        let text = std::fs::read_to_string(&path).expect("a props file reads");
        let table: toml::Table = text
            .parse()
            .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        for row in table
            .get("prop")
            .and_then(toml::Value::as_array)
            .into_iter()
            .flatten()
        {
            let (Some(id), Some(generator)) = (
                row.get("id").and_then(toml::Value::as_integer),
                row.get("generator").and_then(toml::Value::as_str),
            ) else {
                continue;
            };
            names.insert(
                u16::try_from(id).expect("a 16-bit id"),
                generator.to_owned(),
            );
        }
    }
    names
}

/// Every pack's loaded props, each pack alone, with its name.
fn props_by_pack() -> Vec<(String, Vec<PropOpenModel>)> {
    let source = repo_source();
    let assets = repo_assets(&source);
    let names = pack_names(&assets).expect("the pack names read");
    names
        .into_iter()
        .map(|name| {
            let order = name.parse().expect("a pack name parses");
            let models =
                load_open_models(&assets, &order).unwrap_or_else(|e| panic!("pack {name}: {e}"));
            (name, models.props)
        })
        .collect()
}

/// Why `p`'s exact-bounds `mesh` is oriented wrongly, or `None` when it turns only by its own
/// yaw and meets `rule` in `p`'s box.
pub(crate) fn exact_placement_error(
    p: &PropOpenModel,
    mesh: &OpenModelMesh,
    rule: &SizeRule,
) -> Option<String> {
    if !mesh.exact_bounds {
        return None;
    }
    let yaw = mesh.yaw_quarters % 4;
    let turns = mesh.fit_turns(p.min, p.max);
    if turns != yaw {
        return Some(format!(
            "{:#06x}: exact-bounds turns {turns} != its yaw {yaw}",
            p.id
        ));
    }
    let size = [0, 1, 2].map(|axis| p.max[axis] - p.min[axis]);
    let faults = size_faults(mesh, size, rule);
    if !faults.is_empty() {
        return Some(format!("{:#06x} at yaw {yaw}: {faults:?}", p.id));
    }
    None
}

#[test]
fn every_model_lies_along_its_box() {
    let mut failures = Vec::new();
    let rows: BTreeMap<u16, _> = stunt_gen_pack()
        .recipe
        .into_iter()
        .map(|r| (r.id, r))
        .collect();
    for (pack, props) in props_by_pack() {
        for p in &props {
            let Some(mesh) = &p.mesh else { continue };
            if mesh.exact_bounds {
                let rule = rows
                    .get(&p.id)
                    .filter(|_| pack == "stunt-gen")
                    .map_or_else(SizeRule::default, |r| r.size_rule(p));
                // Trial branch only (#3505): today's builder draws the P-51 at nine tenths of
                // its box's height, and the trial keeps that so the two compare like for like.
                let rule = if pack == "plane-trial" && p.id == 0x7F06 {
                    SizeRule {
                        off: [None, Some([0.85, 1.0]), None],
                        ..rule
                    }
                } else {
                    rule
                };
                if let Some(failure) = exact_placement_error(p, mesh, &rule) {
                    failures.push(format!("{failure} ({pack})"));
                }
                continue;
            }
            let Some((sx, sz)) = horizontal_sides(mesh) else {
                continue;
            };
            let (bx, bz) = box_sides(p);
            // Exact ties only: a tied mesh or box has no long axis to check.
            if tied(sx, sz) || tied(bx, bz) {
                continue;
            }
            let turns = mesh.fit_turns(p.min, p.max);
            let (tx, tz) = if turns % 2 == 1 { (sz, sx) } else { (sx, sz) };
            if (tx >= tz) != (bx >= bz) {
                failures.push(format!(
                    "{:#06x} ({pack}): box {bx:.2} x {bz:.2} m, mesh {sx:.2} x {sz:.2} m, turns {turns}; \
                     give the mesh a strict long axis, or use :z or yaw",
                    p.id
                ));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} rows lie across their box:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn no_new_generator_relies_on_the_tie() {
    let names = generator_names();
    let mut tied_names = BTreeSet::new();
    for (pack, props) in props_by_pack() {
        if pack != super::GENERATED {
            continue;
        }
        for p in &props {
            let Some(mesh) = &p.mesh else { continue };
            if mesh.exact_bounds {
                continue;
            }
            let Some((sx, sz)) = horizontal_sides(mesh) else {
                continue;
            };
            let (bx, bz) = box_sides(p);
            let long_box = bx.max(bz) >= LONG_BOX * bx.min(bz) && bx.min(bz) > 0.0;
            if let Some(name) = names.get(&p.id).filter(|_| long_box && tied(sx, sz)) {
                tied_names.insert(name.clone());
            }
        }
    }
    let table: toml::Table = TIES.parse().expect("the tie list parses");
    let listed: BTreeSet<&str> = table
        .get("names")
        .and_then(toml::Value::as_array)
        .expect("the tie list has names")
        .iter()
        .filter_map(toml::Value::as_str)
        .collect();
    let new: Vec<&String> = tied_names
        .iter()
        .filter(|n| !listed.contains(n.as_str()))
        .collect();
    let unused: Vec<&&str> = listed
        .iter()
        .filter(|n| !tied_names.contains(**n))
        .collect();
    assert!(
        new.is_empty() && unused.is_empty(),
        "tie list out of date.\nNew tied generators (check the sheet, then add to data/open/rules/square-meshes.toml, or give the mesh a strict long axis): {new:?}\nListed but no longer tied or used (remove): {unused:?}"
    );
}

/// Exact-bounds meshes turn only by their own yaw, never by the longer-side heuristic, and an
/// asymmetric fixture built in its yawed local box fails placement under a wrong yaw.
#[test]
fn exact_bounds_meshes_place_by_yaw_alone() {
    let prop = |id| PropOpenModel {
        id,
        min: [-2.0, 0.0, -0.5],
        max: [2.0, 2.0, 0.5],
        class: PropClass::Other,
        solid: false,
        pass_through: false,
        hide_inside: None,
        flat: false,
        sprite: false,
        plane: None,
        mesh: None,
        colour: None,
        dressing: None,
        scatter: None,
    };
    let p = prop(1);
    let partial = SizeRule {
        off: [Some([0.0, 1.05]); 3],
        flat: false,
    };
    let mesh = |yaw_quarters| OpenModelMesh {
        triangles: vec![([[0.4, 0.0, 1.9], [-0.4, 0.0, 1.9], [0.4, 0.0, -1.9]], 7)],
        yaw_quarters,
        exact_bounds: true,
        ..OpenModelMesh::default()
    };
    assert!(
        exact_placement_error(&p, &mesh(1), &partial).is_none(),
        "{:?}",
        exact_placement_error(&p, &mesh(1), &partial)
    );
    assert!(
        exact_placement_error(&p, &mesh(0), &partial).is_some(),
        "the wrong yaw must leave the box"
    );
    // A z-long mesh in an x-long box would be auto-turned without `exact_bounds`.
    let z_long = OpenModelMesh {
        triangles: vec![([[0.0, 0.0, -1.0], [0.2, 0.0, -1.0], [0.0, 0.5, 1.0]], 7)],
        exact_bounds: true,
        ..OpenModelMesh::default()
    };
    assert_eq!(z_long.fit_turns(p.min, p.max), 0, "no auto-turn");
}

/// An exact-bounds mesh with a non-finite corner fails the size rule instead of passing every
/// comparison.
#[test]
fn exact_bounds_non_finite_vertices_fail() {
    let p = PropOpenModel {
        id: 2,
        min: [-1.0, 0.0, -1.0],
        max: [1.0, 1.0, 1.0],
        class: PropClass::Other,
        solid: false,
        pass_through: false,
        hide_inside: None,
        flat: false,
        sprite: false,
        plane: None,
        mesh: None,
        colour: None,
        dressing: None,
        scatter: None,
    };
    let mesh = |corner: [f32; 3]| OpenModelMesh {
        triangles: vec![([[0.0, 0.0, 0.0], corner, [0.0, 0.5, 0.5]], 7)],
        exact_bounds: true,
        ..OpenModelMesh::default()
    };
    for bad in [
        [f32::NAN, 0.0, 0.0],
        [0.0, f32::INFINITY, 0.0],
        [0.0, 0.0, f32::NEG_INFINITY],
    ] {
        let failure = exact_placement_error(&p, &mesh(bad), &SizeRule::default())
            .expect("non-finite vertex fails");
        assert!(failure.contains("NonFinite"), "{failure}");
    }
}
