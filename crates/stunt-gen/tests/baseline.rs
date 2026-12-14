//! Pinned meshes for the tree prism callers, a building and a core generator.
//!
//! The digest covers every field of `OpenModelMesh` in order, so a change to a vertex, a
//! triangle, a paint index, a corner colour, a corner normal, a lamp or an orientation field
//! fails the test.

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
fn u64s(out: &mut Vec<u8>, v: u64) {
    out.extend_from_slice(&v.to_le_bytes());
}

/// Appends `v`'s bit pattern little-endian.
fn f32s(out: &mut Vec<u8>, v: f32) {
    u64s(out, u64::from(v.to_bits()));
}

fn point(out: &mut Vec<u8>, p: [f32; 3]) {
    for c in p {
        f32s(out, c);
    }
}

/// A 128-bit FNV-1a digest of every field of `mesh`, in order.
fn digest(mesh: &OpenModelMesh) -> String {
    let mut bytes = Vec::new();
    u64s(&mut bytes, u64::try_from(mesh.triangles.len()).unwrap());
    for (corners, paint) in &mesh.triangles {
        bytes.push(*paint);
        for corner in corners {
            point(&mut bytes, *corner);
        }
    }
    bytes.push(mesh.yaw_quarters);
    bytes.push(u8::from(mesh.keep_orientation));
    u64s(&mut bytes, u64::try_from(mesh.parts.len()).unwrap());
    for part in &mesh.parts {
        u64s(&mut bytes, u64::try_from(part.triangles.start).unwrap());
        u64s(&mut bytes, u64::try_from(part.triangles.end).unwrap());
        point(&mut bytes, part.pivot);
        point(&mut bytes, part.axis);
        bytes.extend_from_slice(&part.operand.to_le_bytes());
    }
    u64s(&mut bytes, u64::try_from(mesh.smooth.len()).unwrap());
    for smooth in &mesh.smooth {
        u64s(&mut bytes, u64::try_from(smooth.triangle).unwrap());
        for n in smooth.normals {
            point(&mut bytes, n);
        }
        bytes.extend_from_slice(&smooth.ramp);
    }
    u64s(
        &mut bytes,
        u64::try_from(mesh.corner_colours.len()).unwrap(),
    );
    for colours in &mesh.corner_colours {
        for c in colours {
            bytes.extend_from_slice(c);
        }
    }
    u64s(
        &mut bytes,
        u64::try_from(mesh.corner_normals.len()).unwrap(),
    );
    for normals in &mesh.corner_normals {
        for n in normals {
            point(&mut bytes, *n);
        }
    }
    u64s(&mut bytes, u64::try_from(mesh.lamps.len()).unwrap());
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

/// The pinned digests, captured at `origin/main` before the typed prism migration.
const PINNED: [(&str, &str); 10] = [
    ("round:faceted-trunk", "d5d67d27088729397a8d3a5927f73170"),
    (
        "round:faceted-trunk:542",
        "e8b003712d13d1ca29b6c3beb1fdaa57",
    ),
    ("round:smooth-trunk", "3f9374a96ee6f2622af0d23efe064faf"),
    ("round:smooth-trunk:542", "f15bdd03520e2e39ebb7eb5e5dc25744"),
    ("pine:capped-apex", "b957bc42f9eb2412955f3eb4917c4c5f"),
    ("pine:capped-apex:542", "d0c5d02105693f6721e59b83d4b2b922"),
    ("palm:pot-and-trunk", "2b1e77a80bc9f60ad96c450093e6ef1b"),
    ("palm:pot-and-trunk:542", "f3156a30e80b25fcb16a17c75f7893cd"),
    ("building:saloon", "dfd9f4d393151904872cc998d446b7bd"),
    ("core:helicopter", "86382614c038b6eeda2ae21f7b9650a7"),
];

#[test]
fn baseline_meshes_are_pinned() {
    let cases = cases();
    assert_eq!(cases.len(), PINNED.len(), "pinned case count");
    let got: Vec<(&str, String)> = cases
        .iter()
        .map(|(name, mesh)| {
            println!(
                "{name:<24} {} {} tris, {} colours, {} normals, {} lamps",
                digest(mesh),
                mesh.triangles.len(),
                mesh.corner_colours.len(),
                mesh.corner_normals.len(),
                mesh.lamps.len()
            );
            (*name, digest(mesh))
        })
        .collect();
    for ((name, digest), (pinned_name, want)) in got.iter().zip(PINNED) {
        assert_eq!(*name, pinned_name, "case order");
        assert_eq!(digest, want, "{name}");
    }
}
