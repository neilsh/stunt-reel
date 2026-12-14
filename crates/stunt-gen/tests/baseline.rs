//! Pinned meshes for the tree prism callers, a building and a core generator.
//!
//! The digest covers every field of `OpenModelMesh` in order. Positions and normals are
//! rounded to 0.0001 for these fixtures. Discrete fields are exact.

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

/// Appends `v` little-endian.
fn append_u64(out: &mut Vec<u8>, v: u64) {
    out.extend_from_slice(&v.to_le_bytes());
}

/// Appends a quantized component little-endian.
#[expect(
    clippy::cast_possible_truncation,
    reason = "the value is rounded and checked"
)]
fn append_component(out: &mut Vec<u8>, v: f32) {
    assert!(
        v.is_finite() && v.abs() < 100_000.0,
        "invalid mesh component: {v}"
    );
    out.extend_from_slice(&((f64::from(v) * 10_000.0).round() as i64).to_le_bytes());
}

fn point(out: &mut Vec<u8>, p: [f32; 3]) {
    for c in p {
        append_component(out, c);
    }
}

/// Hashes each field of `mesh` in order using two 64-bit FNV-1a folds.
fn digest(mesh: &OpenModelMesh) -> String {
    let mut bytes = Vec::new();
    append_u64(&mut bytes, u64::try_from(mesh.triangles.len()).unwrap());
    for (corners, paint) in &mesh.triangles {
        bytes.push(*paint);
        for corner in corners {
            point(&mut bytes, *corner);
        }
    }
    bytes.push(mesh.yaw_quarters);
    bytes.push(u8::from(mesh.keep_orientation));
    append_u64(&mut bytes, u64::try_from(mesh.parts.len()).unwrap());
    for part in &mesh.parts {
        append_u64(&mut bytes, u64::try_from(part.triangles.start).unwrap());
        append_u64(&mut bytes, u64::try_from(part.triangles.end).unwrap());
        point(&mut bytes, part.pivot);
        point(&mut bytes, part.axis);
        bytes.extend_from_slice(&part.operand.to_le_bytes());
    }
    append_u64(&mut bytes, u64::try_from(mesh.smooth.len()).unwrap());
    for smooth in &mesh.smooth {
        append_u64(&mut bytes, u64::try_from(smooth.triangle).unwrap());
        for n in smooth.normals {
            point(&mut bytes, n);
        }
        bytes.extend_from_slice(&smooth.ramp);
    }
    append_u64(
        &mut bytes,
        u64::try_from(mesh.corner_colours.len()).unwrap(),
    );
    for colours in &mesh.corner_colours {
        for c in colours {
            bytes.extend_from_slice(c);
        }
    }
    append_u64(
        &mut bytes,
        u64::try_from(mesh.corner_normals.len()).unwrap(),
    );
    for normals in &mesh.corner_normals {
        for n in normals {
            point(&mut bytes, *n);
        }
    }
    append_u64(&mut bytes, u64::try_from(mesh.lamps.len()).unwrap());
    for (at, index) in &mesh.lamps {
        point(&mut bytes, *at);
        bytes.push(*index);
    }
    let hash = |offset: u64| {
        bytes.iter().fold(offset, |h, b| {
            (h ^ u64::from(*b)).wrapping_mul(0x0000_0100_0000_01b3)
        })
    };
    format!(
        "{:016x}{:016x}",
        hash(0xcbf2_9ce4_8422_2325),
        hash(0x8422_2325_cbf2_9ce4)
    )
}

/// The pinned digests, captured on Windows and Linux at `a961d833` before the migration.
const PINNED: [(&str, &str); 10] = [
    ("round:faceted-trunk", "b38a7f394d7e7a71480bd1eac15c1414"),
    (
        "round:faceted-trunk:542",
        "8daa5b4adf0d18d2323b2f03c9dab69b",
    ),
    ("round:smooth-trunk", "8178e109e23c9394e775b7503c7c22c5"),
    ("round:smooth-trunk:542", "bdacbe5f89036345d30f2b3b35a4e4e8"),
    ("pine:capped-apex", "345f540fa48b963a7599042377eced67"),
    ("pine:capped-apex:542", "8be9d18e010a83f2ab07271b65868b73"),
    ("palm:pot-and-trunk", "fdda70993cecd026b16c54b84224ed67"),
    ("palm:pot-and-trunk:542", "84fe33afb02dbcfdf563244383f56d2c"),
    ("building:saloon", "7241ade8d955d5b0e962453d37045f29"),
    ("core:helicopter", "d8194f084c799a61deafedb82974f4c0"),
];

#[test]
fn baseline_meshes_are_pinned() {
    let cases = cases();
    assert_eq!(cases.len(), PINNED.len(), "pinned case count");
    for ((name, mesh), (pinned_name, expected_digest)) in cases.into_iter().zip(PINNED) {
        assert_eq!(name, pinned_name, "case order");
        assert_eq!(digest(&mesh), expected_digest, "{name}");
    }
}
