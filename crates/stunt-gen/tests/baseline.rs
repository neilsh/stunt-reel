//! Pinned meshes for the tree prism callers, a building and core generators.
//!
//! The digest covers every field of `OpenModelMesh` in order. Positions and normals are
//! rounded to 0.0001 for these fixtures. Discrete fields are exact.

#![expect(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "the inputs are fixed and a bad one should fail the test"
)]

use stunt_core::world::{OpenModelMesh, generator_mesh};
use stunt_gen::building::{Building, BuildingParams, Kind, KindParams, build_masses, check_masses};
use stunt_gen::model::Model;
use stunt_gen::recipe::Recipe as _;
use stunt_gen::recipe::{Site, build_row};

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
        ("building:saloon", masses_saloon(building)),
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
    append_u64(&mut bytes, u64::try_from(mesh.joints.len()).unwrap());
    for joint in &mesh.joints {
        append_u64(&mut bytes, u64::try_from(joint.triangles.start).unwrap());
        append_u64(&mut bytes, u64::try_from(joint.triangles.end).unwrap());
        point(&mut bytes, joint.pivot);
        point(&mut bytes, joint.axis);
        bytes.extend_from_slice(&joint.operand.to_le_bytes());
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
    if mesh.exact_bounds {
        bytes.push(1);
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

/// The pinned digests: the building's captured at `a961d833` before the migration, the trees'
/// re-pinned when they moved to exact sizing (#3548).
const PINNED: [(&str, &str); 9] = [
    ("round:faceted-trunk", "415db2ec203de28b5986031cdf5c94a4"),
    (
        "round:faceted-trunk:542",
        "c0d264c8d8b1653727c1a829f3b339c8",
    ),
    ("round:smooth-trunk", "34ba0191ae268de2cfc2928997dcadf5"),
    ("round:smooth-trunk:542", "4582c13fa5aa045aa9ec486b23d8a355"),
    ("pine:capped-apex", "8992119499304641bfef6e44c7976452"),
    ("pine:capped-apex:542", "c8d3074bc4de35e923b2e58d839ef2b6"),
    ("palm:pot-and-trunk", "b037e9d94d8748b89fdf7d11cff868db"),
    ("palm:pot-and-trunk:542", "106f013f6a2c110bd4c41f2a74af325c"),
    ("building:saloon", "7241ade8d955d5b0e962453d37045f29"),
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

/// The generators and building kinds the shared geometry serves, at fixed seeds.
fn generated_cases() -> Vec<(String, OpenModelMesh)> {
    let mut cases = Vec::new();
    for name in ["ship:deck:narrow", "ship:bow:thin"] {
        cases.push((name.to_owned(), generator_mesh(name).expect(name)));
    }
    for kind in [Kind::Pier, Kind::StiltHuts] {
        for seed in 0..3 {
            let p = KindParams {
                kind,
                front: None,
                style: None,
                features: Vec::new(),
            };
            let site = Site {
                size: [12.0, 7.0, 9.0],
                seed,
                budget: 2000,
            };
            let mut m = Model::new();
            Building::build(&p, &site, &mut m);
            cases.push((format!("{kind:?}:{seed}"), m.finish(site.size)));
        }
    }
    cases
}

/// The pinned digests of [`generated_cases`], captured at `0115f731` before the migration; the pier and stilt
/// huts again when they filled their boxes (#3587).
const PINNED_GENERATED: [(&str, &str); 8] = [
    ("ship:deck:narrow", "1a6c4e67eaae0a15b754006f43bf9d84"),
    ("ship:bow:thin", "7aa4d81e9f64ab050ac25f84b8401580"),
    ("Pier:0", "9038fc1124a7e08236be8affd866b43f"),
    ("Pier:1", "7bc5734d62221f9cf721eb80ea3114a9"),
    ("Pier:2", "c8f5c3538e94470a3d612f6723ce6bcf"),
    ("StiltHuts:0", "bf06c6993bedf71a406392d01c69ad97"),
    ("StiltHuts:1", "0e4e70fc7b57d61a2e7661b5b0fa2337"),
    ("StiltHuts:2", "2043fa5e1cb93072c6d37de7c38442f7"),
];

#[test]
fn generated_meshes_are_pinned() {
    let cases = generated_cases();
    assert_eq!(cases.len(), PINNED_GENERATED.len(), "pinned case count");
    for ((name, mesh), (pinned_name, expected)) in cases.into_iter().zip(PINNED_GENERATED) {
        assert_eq!(name, pinned_name, "case order");
        assert_eq!(digest(&mesh), expected, "{name}");
    }
}

#[test]
fn digest_covers_exact_bounds() {
    let (_, mut mesh) = cases().into_iter().next().expect("a case");
    let pinned = digest(&mesh);
    mesh.exact_bounds = !mesh.exact_bounds;
    assert_ne!(digest(&mesh), pinned);
}

/// The saloon masses design built through the public masses entry point: the same mesh the
/// retired masses row built through `build_row`.
fn masses_saloon(text: &str) -> OpenModelMesh {
    let params: BuildingParams = row(text).try_into().unwrap();
    let site = Site {
        size: [12.0, 7.0, 9.0],
        seed: SEED,
        budget: 440,
    };
    let mut m = Model::new();
    build_masses(&params, &site, &mut m);
    m.finish(site.size)
}

#[test]
fn building_compat_aliases_remain() {
    use stunt_gen::building::{Awning, Axis, Bands, Emblem, Mass};
    use stunt_gen::parts::front::Shape;
    use stunt_gen::{Colour, Side};
    assert_eq!(stunt_gen::building::MASSES, 4);
    assert_eq!(stunt_gen::building::DESIGN_MASSES, 8);
    let mass = Mass {
        rect: [0.0, 0.0, 1.0, 1.0],
        h: 1.0,
        bands: Some(Bands {
            colours: vec![Colour::rgb(200, 180, 120)],
            n: 2,
            across: Axis::X,
            check: false,
            rows: 0,
        }),
        emblem: Some(Emblem {
            shape: Shape::Cross,
            colour: Colour::rgb(200, 50, 50),
            at: [0.5, 0.8],
            size: 0.2,
        }),
        awning: Some(Awning {
            colours: vec![Colour::rgb(120, 60, 40)],
            stripes: 4,
            depth: 0.2,
            at: 0.75,
        }),
        ..Mass::default()
    };
    let params = BuildingParams {
        wall: Colour::rgb(128, 128, 128),
        roof_colour: None,
        windows: None,
        storeys: 0,
        front: Side::S,
        masses: vec![mass],
        open_under: false,
        fine_plan: false,
    };
    check_masses(&params, 4).unwrap();
    let site = Site {
        size: [8.0, 6.0, 8.0],
        seed: SEED,
        budget: 2000,
    };
    let mut m = Model::new();
    build_masses(&params, &site, &mut m);
    assert!(m.tris() > 0, "the compat aliases build a model");
    let accepted: BuildingParams =
        row(r##"{ wall = "#808080", masses = [ { box = [0, 0, 1, 1], h = 1.00005 } ] }"##)
            .try_into()
            .unwrap();
    check_masses(&accepted, 4).expect("the accepted mass top height stays valid");
    let rejected: BuildingParams =
        row(r##"{ wall = "#808080", masses = [ { box = [0, 0, 1, 1], h = 1.2 } ] }"##)
            .try_into()
            .unwrap();
    assert!(check_masses(&rejected, 4).is_err());
}
