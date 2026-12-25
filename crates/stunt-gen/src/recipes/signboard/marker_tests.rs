//! Tests of the marker and hung-sign rows (#3449).

use super::*;
use crate::testing::{CheckOpts, check_recipe, recipe_case, row_mesh, toml_row};

/// Each committed marker row: its id, params, box size in metres, and the shape's triangle and
/// placement counts from `shapes.csv`.
const ROWS: &[(&str, &str, [f32; 3], u32, u32)] = &[
    (
        "0x3D06",
        r#"{ kind = "roadside_board", style = "bar" }"#,
        [0.36, 2.18, 0.18],
        56,
        0,
    ),
    (
        "0x3D09",
        r#"{ kind = "roadside_board", style = "cafe" }"#,
        [3.44, 2.28, 0.28],
        44,
        0,
    ),
    (
        "0x3D0D",
        r#"{ kind = "target", style = "bullseye" }"#,
        [1.22, 1.22, 1.22],
        256,
        0,
    ),
    (
        "0x3D12",
        r#"{ kind = "braced_board", style = "notice" }"#,
        [8.23, 4.28, 3.33],
        137,
        0,
    ),
    (
        "0x3D14",
        r#"{ kind = "braced_board", style = "torn" }"#,
        [8.23, 4.55, 3.33],
        77,
        0,
    ),
    (
        "0x3D15",
        r#"{ kind = "logo_board", style = "mark" }"#,
        [1.64, 2.90, 0.10],
        10,
        0,
    ),
    (
        "0x3D1A",
        r#"{ kind = "logo_board", style = "pharmacy" }"#,
        [0.56, 0.63, 0.06],
        88,
        0,
    ),
    (
        "0x3D33",
        r#"{ kind = "logo_board", style = "panel" }"#,
        [2.00, 0.50, 0.10],
        4,
        0,
    ),
    (
        "0x3D3D",
        r#"{ kind = "arrow_blade", style = "bed" }"#,
        [1.00, 2.54, 0.30],
        118,
        0,
    ),
    (
        "0x3D3E",
        r#"{ kind = "arrow_blade", style = "fork" }"#,
        [1.44, 3.26, 0.44],
        240,
        0,
    ),
    (
        "0x3D3F",
        r#"{ kind = "arrow_blade", style = "pump" }"#,
        [0.72, 2.97, 0.36],
        147,
        0,
    ),
    (
        "0x3D40",
        r#"{ kind = "arrow_blade", style = "wedge" }"#,
        [1.40, 2.74, 0.74],
        140,
        0,
    ),
    (
        "0x3D4B",
        r#"{ kind = "hand", style = "point", front = "e" }"#,
        [4.28, 1.70, 0.98],
        96,
        0,
    ),
    (
        "0x3D54",
        r#"{ kind = "target", style = "archery" }"#,
        [1.84, 1.84, 1.40],
        54,
        0,
    ),
    (
        "0x3D55",
        r#"{ kind = "hand", style = "thumb", front = "e" }"#,
        [0.96, 0.95, 0.34],
        114,
        0,
    ),
    (
        "0x3D56",
        r#"{ kind = "totem", style = "paired", colours = "tan" }"#,
        [2.44, 4.09, 0.77],
        305,
        0,
    ),
    (
        "0x3D57",
        r#"{ kind = "totem", style = "paired", colours = "sage" }"#,
        [2.44, 4.60, 0.77],
        305,
        0,
    ),
    (
        "0x3D58",
        r#"{ kind = "totem", style = "paired", colours = "moss" }"#,
        [2.44, 3.06, 0.77],
        305,
        0,
    ),
    (
        "0x3D59",
        r#"{ kind = "totem", style = "crowned", colours = "crimson" }"#,
        [1.46, 1.78, 0.45],
        295,
        0,
    ),
    (
        "0x3D5A",
        r#"{ kind = "roadside_board", style = "hazard" }"#,
        [4.39, 3.66, 1.13],
        68,
        0,
    ),
    (
        "0x3D60",
        r#"{ kind = "hand", style = "point", front = "e" }"#,
        [12.83, 5.10, 2.96],
        96,
        0,
    ),
    (
        "0x3D61",
        r#"{ kind = "hand", style = "point", front = "w" }"#,
        [4.28, 1.70, 0.98],
        96,
        0,
    ),
    (
        "0x3D62",
        r#"{ kind = "hand", style = "point", front = "w" }"#,
        [12.83, 5.10, 2.96],
        96,
        0,
    ),
];

/// The mesh of the committed row `id` under a budget of `budget` triangles.
fn build(id: &str, budget: u32) -> stunt_core::world::OpenModelMesh {
    let (_, row, size, ..) = ROWS
        .iter()
        .find(|(known, ..)| *known == id)
        .unwrap_or_else(|| panic!("no row {id}"));
    build_row(
        Signboard::NAME,
        toml_row(row),
        &Site {
            size: *size,
            seed: 0,
            budget,
        },
    )
    .unwrap_or_else(|err| panic!("{id}: {err}"))
}

#[test]
fn the_marker_rows_fill_their_boxes_with_closed_outward_solids() {
    let cases: Vec<_> = ROWS
        .iter()
        .map(|&(id, row, ..)| recipe_case(id, row))
        .collect();
    let counts: Vec<_> = ROWS.iter().map(|&(.., tris, near)| (tris, near)).collect();
    check_recipe::<Signboard>(
        &cases,
        &counts,
        CheckOpts {
            fit: Signboard::FIT,
            // Solids that touch share edges; `every_marker_row_is_closed` checks the surface.
            closed_solids: false,
            allow_empty: false,
        },
    );
}

#[test]
fn every_marker_row_is_closed() {
    for &(id, .., tris, near) in ROWS {
        let mesh = build(id, budget(tris, near));
        // Every directed edge is met by as many of its reverse.
        let mut edges = std::collections::HashMap::new();
        // Decals are flat marks on the solids, not part of their surface.
        for (corners, _) in &mesh.triangles[..mesh.triangles.len() - mesh.decals] {
            let [a, b, c] = corners.map(|p| p.map(f32::to_bits));
            for (from, to) in [(a, b), (b, c), (c, a)] {
                let (key, way) = if from < to {
                    ((from, to), 1i32)
                } else {
                    ((to, from), -1)
                };
                *edges.entry(key).or_insert(0) += way;
            }
        }
        assert!(edges.values().all(|&n| n == 0), "{id}: an open edge");
    }
}

#[test]
fn every_marker_row_draws_whole_at_its_own_budget() {
    for &(id, .., tris, near) in ROWS {
        let own = budget(tris, near);
        // 0x3D09 stays as approved: its back drops a word bar and the diamond.
        if id == "0x3D09" {
            continue;
        }
        let huge = build(id, 100_000).triangles.len();
        assert_eq!(
            build(id, own).triangles.len(),
            huge,
            "{id}: a piece dropped at its own budget {own}"
        );
    }
}

#[test]
fn the_west_pointing_hand_mirrors_the_east_one() {
    let size = [4.28, 1.70, 0.98];
    let east = row_mesh::<Signboard>(
        r#"{ kind = "hand", style = "point", front = "e" }"#,
        size,
        0,
        2000,
    );
    let west = row_mesh::<Signboard>(
        r#"{ kind = "hand", style = "point", front = "w" }"#,
        size,
        0,
        2000,
    );
    // Corners to the centimetre; mirroring changes how faces split, not where corners are.
    #[expect(
        clippy::cast_possible_truncation,
        reason = "corners are a few metres from the origin"
    )]
    let points = |mesh: &stunt_core::world::OpenModelMesh, sign: f32| {
        mesh.triangles
            .iter()
            .flat_map(|(corners, _)| corners.iter())
            .map(|p| [sign * p[0], p[1], p[2]].map(|v| (v * 100.0).round() as i64))
            .collect::<std::collections::BTreeSet<_>>()
    };
    assert_eq!(points(&east, 1.0), points(&west, -1.0));
}

#[test]
fn a_style_of_another_kind_or_none_is_rejected() {
    for bad in [
        r#"{ kind = "hand", front = "e" }"#,
        r#"{ kind = "hand", style = "paired", front = "e" }"#,
        r#"{ kind = "hand", style = "point" }"#,
        r#"{ kind = "totem", style = "paired" }"#,
        r#"{ kind = "roadside_board" }"#,
        r#"{ kind = "arrow_blade", style = "cafe" }"#,
        r#"{ kind = "target", style = "mark" }"#,
        r#"{ kind = "logo_board", style = "torn" }"#,
        r#"{ kind = "braced_board", style = "panel" }"#,
        r#"{ kind = "notice", style = "cafe" }"#,
        r#"{ kind = "target", style = "archery", colours = "tan" }"#,
    ] {
        let err = check_row(Signboard::NAME, toml_row(bad)).expect_err(bad);
        assert!(err.to_string().contains(Signboard::NAME), "{bad}: {err}");
    }
}

/// The stretch must have nothing to do: each row is authored to its box, so a later switch to
/// [`FitMode::Exact`] moves no corner.
#[test]
fn every_marker_row_is_authored_at_its_true_size() {
    for &(id, row, size, tris, near) in ROWS {
        let params: <Signboard as Recipe>::Params =
            Deserialize::deserialize(toml_row(row)).unwrap_or_else(|err| panic!("{id}: {err}"));
        let site = Site {
            size,
            seed: 0,
            budget: budget(tris, near),
        };
        let mut model = Model::new();
        Signboard::build(&params, &site, &mut model);
        // Unstretched: the corners as the recipe wrote them.
        let mesh = model.finish_with(size, FitMode::Exact);
        let want = [
            [-size[0] / 2.0, size[0] / 2.0],
            [0.0, size[1]],
            [-size[2] / 2.0, size[2] / 2.0],
        ];
        for (axis, [lo, hi]) in want.into_iter().enumerate() {
            let (got_lo, got_hi) = mesh
                .triangles
                .iter()
                .flat_map(|(corners, _)| corners.iter().map(|p| p[axis]))
                .fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(v), b.max(v)));
            assert!(
                (got_lo - lo).abs() < 0.005 && (got_hi - hi).abs() < 0.005,
                "{id}: axis {axis} spans {got_lo}..{got_hi}, its box {lo}..{hi}"
            );
        }
    }
}
