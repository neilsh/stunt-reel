//! Box-proportioned generators for the stock crew and stunt figures (issue #2047): a low-poly
//! person of slanted boxes in one of a few poses, facing `+z`, `y` up, filling a unit box.
//!
//! A row names one as `person:<pose>:<colour>`, such as `person:standing:red`; the colour is the
//! clothing, with skin and hair in fixed ramps. The open-model fit stretches it to the shape's
//! measured box.

use super::open_model::OpenModelMesh;
use super::open_model_gen::{cuboid, hexahedron};
use super::open_model_plane::Paint;

/// The poses a `person:<pose>:<colour>` row may name.
pub const PERSON_POSES: &[&str] = &[
    "standing", "holding", "camera", "arms_out", "hanging", "running", "kneeling",
];

/// The clothing colours a `person:<pose>:<colour>` row may name.
pub const PERSON_COLOURS: &[&str] = &[
    "white", "grey", "black", "red", "yellow", "tan", "olive", "blue", "green", "sky", "brown",
];

/// Skin: the tan ramp.
const SKIN: Paint = Paint {
    base: 64,
    dim: 12,
    bright: 26,
};

/// Hair and shoes: the dark end of the shadow ramp.
const HAIR: Paint = Paint {
    base: 0,
    dim: 2,
    bright: 6,
};

/// A held prop: bare grey.
const PROP: Paint = Paint {
    base: 32,
    dim: 8,
    bright: 20,
};

/// The upper grey ramp.
const WHITE: Paint = Paint {
    base: 32,
    dim: 20,
    bright: 31,
};

/// The middle grey ramp.
const GREY: Paint = Paint {
    base: 32,
    dim: 8,
    bright: 20,
};

/// The red ramp.
const RED: Paint = Paint {
    base: 16,
    dim: 5,
    bright: 13,
};

/// The brown ramp.
const BROWN: Paint = Paint {
    base: 128,
    dim: 1,
    bright: 7,
};

/// The palette ramp `colour` names, or `None` for a name not in [`PERSON_COLOURS`].
pub(super) fn paint(colour: &str) -> Option<Paint> {
    Some(match colour {
        "white" => WHITE,
        "grey" => GREY,
        "black" => Paint {
            base: 0,
            dim: 3,
            bright: 8,
        },
        "red" => RED,
        "yellow" => Paint {
            base: 64,
            dim: 8,
            bright: 18,
        },
        "tan" => Paint {
            base: 64,
            dim: 10,
            bright: 24,
        },
        "olive" => Paint {
            base: 96,
            dim: 6,
            bright: 20,
        },
        "blue" => Paint {
            base: 136,
            dim: 0,
            bright: 7,
        },
        "green" => Paint {
            base: 168,
            dim: 1,
            bright: 7,
        },
        "sky" => Paint {
            base: 224,
            dim: 3,
            bright: 12,
        },
        "brown" => BROWN,
        _ => return None,
    })
}

/// The mesh of a `person:<pose>:<colour>` name, or `None` when it names no pose or colour.
#[must_use]
pub(super) fn person_mesh(name: &str) -> Option<OpenModelMesh> {
    let mut words = name.split(':');
    if words.next() != Some("person") {
        return None;
    }
    let pose = words.next()?;
    let cloth = paint(words.next()?)?;
    if words.next().is_some() {
        return None;
    }
    let mut m = OpenModelMesh::default();
    let mesh = &mut m;
    // Authored in metres about the feet, `x` across the shoulders.
    match pose {
        "standing" => {
            legs_straight(mesh, cloth);
            upper(mesh, cloth, 0.0);
            arm(mesh, cloth, -1.0, 0.0, [-0.3, 0.75, 0.0]);
            arm(mesh, cloth, 1.0, 0.0, [0.3, 0.75, 0.0]);
        }
        "holding" => {
            legs_straight(mesh, cloth);
            upper(mesh, cloth, 0.0);
            arm(mesh, cloth, -1.0, 0.0, [-0.3, 0.75, 0.0]);
            arm(mesh, cloth, 1.0, 0.0, [0.85, 1.35, 0.0]);
            cuboid(mesh, [0.85, 1.25, -0.12], [1.15, 1.55, 0.12], PROP);
        }
        "camera" => {
            legs_straight(mesh, cloth);
            upper(mesh, cloth, 0.0);
            arm(mesh, cloth, -1.0, 0.0, [-0.12, 1.35, 0.3]);
            arm(mesh, cloth, 1.0, 0.0, [0.2, 1.5, 0.2]);
            cuboid(mesh, [0.08, 1.48, 0.0], [0.34, 1.74, 0.45], PROP);
        }
        "arms_out" => {
            legs_straight(mesh, cloth);
            upper(mesh, cloth, 0.0);
            arm(mesh, cloth, -1.0, 0.0, [-0.8, 1.3, 0.0]);
            arm(mesh, cloth, 1.0, 0.0, [0.8, 1.3, 0.0]);
        }
        "hanging" => {
            legs_straight(mesh, cloth);
            upper(mesh, cloth, 0.0);
            arm(mesh, cloth, -1.0, 0.0, [-0.3, 2.25, 0.0]);
            arm(mesh, cloth, 1.0, 0.0, [0.3, 2.25, 0.0]);
        }
        "running" => {
            leg(mesh, cloth, [-0.11, 0.85, 0.0], [-0.11, 0.08, 0.38]);
            leg(mesh, cloth, [0.11, 0.85, 0.0], [0.11, 0.2, -0.4]);
            upper(mesh, cloth, 0.0);
            arm(mesh, cloth, -1.0, 0.0, [-0.3, 0.85, -0.35]);
            arm(mesh, cloth, 1.0, 0.0, [0.3, 0.9, 0.35]);
        }
        "kneeling" => {
            // One knee up in front, the other on the ground, the body lowered by the thigh.
            let hip = 0.5;
            limb(mesh, [-0.11, hip, 0.0], [-0.11, hip, 0.42], 0.08, cloth);
            leg(mesh, cloth, [-0.11, hip, 0.42], [-0.11, 0.08, 0.42]);
            limb(mesh, [0.11, hip, 0.0], [0.11, 0.06, 0.0], 0.08, cloth);
            limb(mesh, [0.11, 0.06, 0.0], [0.11, 0.06, -0.45], 0.06, cloth);
            let lift = hip - 0.85;
            upper(mesh, cloth, lift);
            arm(mesh, cloth, -1.0, lift, [-0.3, 0.45, 0.1]);
            arm(mesh, cloth, 1.0, lift, [0.25, 0.55, 0.35]);
        }
        _ => return None,
    }
    fill_unit_box(&mut m);
    Some(m)
}

/// Appends two straight legs from the hips to shoes on the ground.
fn legs_straight(mesh: &mut OpenModelMesh, cloth: Paint) {
    for x in [-0.11, 0.11] {
        leg(mesh, cloth, [x, 0.85, 0.0], [x, 0.08, 0.0]);
    }
}

/// Appends a leg from `hip` to `ankle` and a shoe under the ankle.
fn leg(mesh: &mut OpenModelMesh, cloth: Paint, hip: [f32; 3], ankle: [f32; 3]) {
    limb(mesh, hip, ankle, 0.08, cloth);
    let [x, y, z] = ankle;
    cuboid(
        mesh,
        [x - 0.07, y - 0.08, z - 0.08],
        [x + 0.07, y + 0.02, z + 0.14],
        HAIR,
    );
}

/// Appends the torso, neck-less head and hair, raised by `lift` from standing.
fn upper(mesh: &mut OpenModelMesh, cloth: Paint, lift: f32) {
    cuboid(
        mesh,
        [-0.22, 0.82 + lift, -0.11],
        [0.22, 1.45 + lift, 0.11],
        cloth,
    );
    cuboid(
        mesh,
        [-0.1, 1.47 + lift, -0.1],
        [0.1, 1.7 + lift, 0.1],
        SKIN,
    );
    cuboid(
        mesh,
        [-0.11, 1.66 + lift, -0.11],
        [0.11, 1.76 + lift, 0.11],
        HAIR,
    );
}

/// Appends an arm from the shoulder on side `side` (`-1` or `1`), raised by `lift`, to `wrist`,
/// then a hand beyond the wrist.
fn arm(mesh: &mut OpenModelMesh, cloth: Paint, side: f32, lift: f32, wrist: [f32; 3]) {
    let shoulder = [side * 0.29, 1.4 + lift, 0.0];
    limb(mesh, shoulder, wrist, 0.06, cloth);
    let hand = add(wrist, scale(norm(sub(wrist, shoulder)), 0.1));
    limb(mesh, wrist, hand, 0.05, SKIN);
}

/// Appends a square-section box `2 * half` across from `a` to `b`.
fn limb(mesh: &mut OpenModelMesh, a: [f32; 3], b: [f32; 3], half: f32, p: Paint) {
    let d = norm(sub(b, a));
    // A side axis across the limb, then the third axis so (u, d, v) is right-handed.
    let across = if d[0].abs() > 0.7 {
        [0.0, 0.0, 1.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let v = norm(cross(across, d));
    let u = norm(cross(d, v));
    hexahedron(
        mesh,
        |x, y, z| {
            let base = if y { b } else { a };
            let su = if x { half } else { -half };
            let sv = if z { half } else { -half };
            add(base, add(scale(u, su), scale(v, sv)))
        },
        p,
    );
}

/// Stretches the mesh's bounds to the unit box on every axis.
fn fill_unit_box(m: &mut OpenModelMesh) {
    let mut lo = [f32::INFINITY; 3];
    let mut hi = [f32::NEG_INFINITY; 3];
    for corner in m.triangles.iter().flat_map(|(corners, _)| corners) {
        for ((l, h), &v) in lo.iter_mut().zip(hi.iter_mut()).zip(corner) {
            *l = l.min(v);
            *h = h.max(v);
        }
    }
    for (corners, _) in &mut m.triangles {
        for corner in corners {
            for ((v, l), h) in corner.iter_mut().zip(lo).zip(hi) {
                *v = (*v - l) / (h - l).max(1e-6);
            }
        }
    }
}

fn add(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn scale(a: [f32; 3], s: f32) -> [f32; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn norm(a: [f32; 3]) -> [f32; 3] {
    let l = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt().max(1e-6);
    scale(a, 1.0 / l)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bounds(m: &OpenModelMesh) -> ([f32; 3], [f32; 3]) {
        let mut lo = [f32::INFINITY; 3];
        let mut hi = [f32::NEG_INFINITY; 3];
        for c in m.triangles.iter().flat_map(|(cs, _)| cs) {
            for i in 0..3 {
                lo[i] = lo[i].min(c[i]);
                hi[i] = hi[i].max(c[i]);
            }
        }
        (lo, hi)
    }

    #[test]
    fn every_pose_and_colour_fills_the_unit_box() {
        for pose in PERSON_POSES {
            for colour in PERSON_COLOURS {
                let name = format!("person:{pose}:{colour}");
                let m = person_mesh(&name).unwrap_or_else(|| panic!("{name} has a mesh"));
                let (lo, hi) = bounds(&m);
                for i in 0..3 {
                    assert!(
                        lo[i].abs() < 1e-5 && (hi[i] - 1.0).abs() < 1e-5,
                        "{name} axis {i}"
                    );
                }
            }
        }
    }

    /// The lowest point of the figure under its head: shoes on the floor, hands at the top.
    #[test]
    fn feet_on_the_floor_and_hanging_hands_on_top() {
        let shoe_on_floor = |pose: &str| {
            let m = person_mesh(&format!("person:{pose}:red")).expect("mesh");
            m.triangles.iter().any(|(cs, p)| {
                (HAIR.base..=HAIR.base + 8).contains(p) && cs.iter().any(|c| c[1] < 1e-5)
            })
        };
        for pose in PERSON_POSES {
            assert!(shoe_on_floor(pose), "{pose}: a shoe touches y = 0");
        }
        let m = person_mesh("person:hanging:red").expect("mesh");
        assert!(
            m.triangles
                .iter()
                .any(|(cs, p)| (SKIN.base..=SKIN.base + 31).contains(p)
                    && cs.iter().any(|c| c[1] > 1.0 - 1e-5)),
            "hanging: a hand touches y = 1"
        );
    }

    #[test]
    fn colours_change_only_the_clothing() {
        let red = person_mesh("person:standing:red").expect("red");
        let blue = person_mesh("person:standing:blue").expect("blue");
        assert_eq!(red.triangles.len(), blue.triangles.len());
        let fixed = |p: u8| p <= 8 || (32..64).contains(&p) || (64..96).contains(&p);
        let mut differ = 0;
        for ((a, pa), (b, pb)) in red.triangles.iter().zip(&blue.triangles) {
            assert_eq!(a, b, "same geometry");
            if pa == pb {
                assert!(fixed(*pa), "only skin, hair and prop keep their paint");
            } else {
                assert!(
                    !fixed(*pa) && !fixed(*pb),
                    "skin, hair and prop never change"
                );
                differ += 1;
            }
        }
        assert!(differ > 0, "some triangles change colour");
    }

    /// Pins the paint of every person and animal mesh (FNV-1a over each triangle's palette index).
    #[test]
    fn person_and_animal_paint_is_pinned() {
        let mut hash = 0xCBF2_9CE4_8422_2325u64;
        let persons = PERSON_POSES.iter().flat_map(|pose| {
            PERSON_COLOURS
                .iter()
                .map(move |c| format!("person:{pose}:{c}"))
        });
        let animals = crate::world::ANIMAL_KINDS.iter().flat_map(|kind| {
            crate::world::ANIMAL_COLOURS
                .iter()
                .map(move |c| format!("animal:{kind}:{c}"))
        });
        for name in persons.chain(animals) {
            let mesh = crate::world::generator_mesh(&name).expect(&name);
            let count = u32::try_from(mesh.triangles.len()).expect("a small mesh");
            let paints = mesh.triangles.iter().map(|&(_, p)| p);
            for byte in count.to_le_bytes().into_iter().chain(paints) {
                hash = (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01B3);
            }
        }
        assert_eq!(hash, 0xDEEC_F007_6320_20EB, "{hash:#018X}");
    }

    #[test]
    fn unknown_names_have_no_mesh() {
        for name in [
            "person:sitting:red",
            "person:standing:pink",
            "person:standing",
            "person:standing:red:x",
            "vehicle:standing:red",
        ] {
            assert!(person_mesh(name).is_none(), "{name}");
        }
    }
}
