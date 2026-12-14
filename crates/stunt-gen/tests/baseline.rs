//! Mesh layout for the seeded recipes exercised by the prism migration.
//!
//! Vertex positions and normals are checked geometrically. Raw float bits can vary across
//! platforms because these generators use trigonometric functions.

#![expect(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "the inputs are fixed and a bad one should fail the test"
)]

use stunt_core::world::{OpenModelMesh, generator_mesh};
use stunt_gen::template::{Site, build_row};

/// The seed the tree baselines use.
const SEED: u32 = 7;
/// A second seed, so the pinned meshes cover more than one shape draw.
const OTHER_SEED: u32 = 542;

fn row(text: &str) -> toml::Value {
    toml::from_str::<toml::Value>(&format!("p = {text}"))
        .unwrap()
        .get("p")
        .cloned()
        .unwrap()
}

fn tree(text: &str, size: [f32; 3], seed: u32, budget: u32) -> OpenModelMesh {
    build_row("tree", row(text), &Site { size, seed, budget }).unwrap()
}

/// The cases the pinned digest covers.
fn cases() -> Vec<(&'static str, OpenModelMesh)> {
    let round = r##"{ species = "round", leaf = "#647718" }"##;
    let pine = r##"{ species = "pine", leaf = "#546814", lobes = 5 }"##;
    let palm = r##"{ species = "palm", leaf = "#607014", bark = "#8a7a5a", pot = "#8a7a5a" }"##;
    let building = r##"{ wall = "#8a5c3c", windows = "#3c3c4c", storeys = 2, masses = [ { box = [0, 0, 1, 1], h = 1, door = "#4c3024", sign = "#c8a048", text = "SALOON", awning = { colours = ["#7c3c2c", "#d8d0c0"] } } ] }"##;
    let size = [6.0, 9.0, 6.0];
    vec![
        ("round:faceted-trunk", tree(round, size, SEED, 200)),
        (
            "round:faceted-trunk:542",
            tree(round, size, OTHER_SEED, 200),
        ),
        ("round:smooth-trunk", tree(round, size, SEED, 980)),
        ("round:smooth-trunk:542", tree(round, size, OTHER_SEED, 980)),
        ("pine:capped-apex", tree(pine, size, SEED, 980)),
        ("pine:capped-apex:542", tree(pine, size, OTHER_SEED, 980)),
        ("palm:pot-and-trunk", tree(palm, size, SEED, 980)),
        ("palm:pot-and-trunk:542", tree(palm, size, OTHER_SEED, 980)),
        (
            "building:saloon",
            build_row(
                "building",
                row(building),
                &Site {
                    size: [12.0, 7.0, 9.0],
                    seed: SEED,
                    budget: 440,
                },
            )
            .unwrap(),
        ),
        (
            "core:helicopter",
            generator_mesh("helicopter").expect("a known generator"),
        ),
    ]
}

/// Triangle and corner-attribute counts captured before the prism migration.
const BASELINE: [(&str, usize, usize); 10] = [
    ("round:faceted-trunk", 150, 150),
    ("round:faceted-trunk:542", 150, 150),
    ("round:smooth-trunk", 576, 576),
    ("round:smooth-trunk:542", 576, 576),
    ("pine:capped-apex", 86, 86),
    ("pine:capped-apex:542", 86, 86),
    ("palm:pot-and-trunk", 100, 100),
    ("palm:pot-and-trunk:542", 100, 100),
    ("building:saloon", 392, 392),
    ("core:helicopter", 232, 0),
];

#[test]
fn baseline_mesh_layouts_are_preserved() {
    let cases = cases();
    assert_eq!(cases.len(), BASELINE.len(), "baseline case count");
    for ((name, mesh), (expected, triangles, colours)) in cases.into_iter().zip(BASELINE) {
        assert_eq!(name, expected, "case order");
        assert_eq!(mesh.triangles.len(), triangles, "{name}: triangles");
        assert_eq!(mesh.corner_colours.len(), colours, "{name}: colours");
        assert_eq!(mesh.corner_normals.len(), triangles, "{name}: normals");
        assert!(mesh.lamps.is_empty(), "{name}: lamps");
        for (corners, _) in mesh.triangles {
            assert!(
                corners.into_iter().flatten().all(f32::is_finite),
                "{name}: non-finite position"
            );
        }
        for normals in mesh.corner_normals {
            for n in normals {
                let length_sq = n.into_iter().map(|x| x * x).sum::<f32>();
                // The legacy helicopter uses zero for corners without a smooth normal.
                let has_no_smooth_normal = colours == 0 && length_sq <= f32::EPSILON;
                assert!(
                    has_no_smooth_normal || (length_sq - 1.0).abs() < 1e-4,
                    "{name}: expected a unit normal, got {n:?}"
                );
            }
        }
    }
}
