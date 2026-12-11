//! The `animal:<kind>:<colour>` family (issue #2057): low-poly quadrupeds and a sitting bird in a
//! unit box, nose toward `+z`, feet or belly on `y = 0`; no game geometry.

use super::super::open_model_vehicle::paint;
use super::scenery_ship::{orient, suffixes};
use super::{OpenModelMesh, Paint, cuboid, loft};

/// The kinds an `animal:<kind>:<colour>` row may name, by build: tall-necked,
/// deep-bodied, short-legged, and a sitting bird.
pub const ANIMAL_KINDS: &[&str] = &["large", "small", "low", "bird"];

/// The coat colours an `animal:<kind>:<colour>` row may name: island palette ramps only.
pub const ANIMAL_COLOURS: &[&str] = &["white", "grey", "black", "tan", "brown", "yellow"];

/// A quadruped's build as shares of the unit box.
struct Quadruped {
    /// Top of the legs, where the belly starts.
    leg_top: f32,
    /// Top of the back.
    back: f32,
    /// Rear and front of the body along `z`.
    body: (f32, f32),
    /// Bottom and top of the head.
    head: (f32, f32),
    /// Back of the head along `z`; the head runs to `z = 1`.
    head_back: f32,
}

/// The mesh of an `animal:<kind>:<colour>` name, or `None` when it names no kind or colour.
/// A `:z` suffix quarter-turns it and a `:t` suffix half-turns it, as for ship sections, so
/// a row can put the face where the game shape's is.
pub(super) fn mesh(name: &str) -> Option<OpenModelMesh> {
    let (base, long_z, half) = suffixes(name);
    let mut mesh = unturned(base)?;
    orient(&mut mesh, long_z, half);
    Some(mesh)
}

/// The mesh of a bare `animal:<kind>:<colour>` name, facing `+z`.
fn unturned(name: &str) -> Option<OpenModelMesh> {
    let mut words = name.split(':');
    if words.next() != Some("animal") {
        return None;
    }
    let kind = words.next()?;
    let colour = words.next()?;
    if words.next().is_some() || !ANIMAL_COLOURS.contains(&colour) {
        return None;
    }
    let coat = paint(colour)?;
    // Hooves dark, except on a black coat where they would vanish into it.
    let hoof = paint(if colour == "black" { "grey" } else { "black" })?;
    let spec = match kind {
        "large" => Quadruped {
            leg_top: 0.5,
            back: 0.8,
            body: (0.12, 0.74),
            head: (0.68, 1.0),
            head_back: 0.8,
        },
        "small" => Quadruped {
            leg_top: 0.45,
            back: 0.85,
            body: (0.1, 0.82),
            head: (0.6, 1.0),
            head_back: 0.82,
        },
        "low" => Quadruped {
            leg_top: 0.3,
            back: 1.0,
            body: (0.1, 0.84),
            head: (0.45, 0.92),
            head_back: 0.84,
        },
        "bird" => {
            let beak = paint(if colour == "yellow" { "tan" } else { "yellow" })?;
            return Some(sitting_bird(coat, beak));
        }
        _ => return None,
    };
    Some(quadruped(&spec, coat, hoof))
}

/// A body loft between `z0` and `z1`, from `y0` to `y1`, narrowed by `pinch` at its ends.
fn body(
    mesh: &mut OpenModelMesh,
    (x0, x1): (f32, f32),
    (y0, y1): (f32, f32),
    (z0, z1): (f32, f32),
    coat: Paint,
) {
    let ring = |z: f32, pinch: f32| {
        let dy = (y1 - y0) * pinch;
        let dx = (x1 - x0) * pinch;
        [
            [x0 + dx, y0 + dy, z],
            [x1 - dx, y0 + dy, z],
            [x1 - dx, y1 - dy, z],
            [x0 + dx, y1 - dy, z],
        ]
    };
    let span = z1 - z0;
    loft(
        mesh,
        &[
            ring(z0, 0.25),
            ring(z0 + span * 0.15, 0.0),
            ring(z1 - span * 0.15, 0.0),
            ring(z1, 0.25),
        ],
        coat,
        coat,
        coat,
    );
}

/// Appends a leg of half-widths `(hx, hz)` from its `top` centre down to its `foot` centre on `paint`.
fn limb(
    mesh: &mut OpenModelMesh,
    top: [f32; 3],
    foot: [f32; 3],
    (hx, hz): (f32, f32),
    paint: Paint,
) {
    let ring = |[x, y, z]: [f32; 3]| {
        [
            [x - hx, y, z - hz],
            [x + hx, y, z - hz],
            [x + hx, y, z + hz],
            [x - hx, y, z + hz],
        ]
    };
    let [t, b] = [ring(top), ring(foot)];
    let ([t0, t1, t2, t3], [b0, b1, b2, b3]) = (t, b);
    // Four sides, then the top and the sole.
    for (((&b0, &b1), &t0), &t1) in b
        .iter()
        .zip(b.iter().cycle().skip(1))
        .zip(&t)
        .zip(t.iter().cycle().skip(1))
    {
        super::quad(mesh, [b0, b1, t1, t0], paint);
    }
    super::quad(mesh, [t0, t3, t2, t1], paint);
    super::quad(mesh, [b0, b1, b2, b3], paint);
}

/// Four legs with hooves, a body, a neck, a head and a tail.
fn quadruped(spec: &Quadruped, coat: Paint, hoof: Paint) -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    let (z0, z1) = spec.body;
    let hoof_top = (spec.leg_top * 0.15).min(0.06);
    let half = (0.09, 0.035);
    for x in [0.25, 0.75] {
        for z in [z0 + 0.08, z1 - 0.08] {
            limb(
                &mut mesh,
                [x, spec.leg_top + 0.05, z],
                [x, hoof_top, z],
                half,
                coat,
            );
            limb(&mut mesh, [x, hoof_top, z], [x, 0.0, z], half, hoof);
        }
    }
    body(
        &mut mesh,
        (0.05, 0.95),
        (spec.leg_top, spec.back),
        spec.body,
        coat,
    );
    // Neck from the shoulders up to the head.
    let (h0, h1) = spec.head;
    let neck_low = f32::midpoint(spec.leg_top, spec.back);
    loft(
        &mut mesh,
        &[
            [
                [0.3, neck_low, z1 - 0.12],
                [0.7, neck_low, z1 - 0.12],
                [0.7, spec.back, z1 - 0.12],
                [0.3, spec.back, z1 - 0.12],
            ],
            [
                [0.32, h0, spec.head_back],
                [0.68, h0, spec.head_back],
                [0.68, h1 - 0.04, spec.head_back + 0.04],
                [0.32, h1 - 0.04, spec.head_back + 0.04],
            ],
        ],
        coat,
        coat,
        coat,
    );
    // Head, its muzzle narrower and darker-tipped.
    cuboid(
        &mut mesh,
        [0.28, h0, spec.head_back],
        [0.72, h1, 1.0 - 0.05],
        coat,
    );
    cuboid(
        &mut mesh,
        [0.34, h0, 0.95],
        [0.66, h0 + (h1 - h0) * 0.6, 1.0],
        hoof,
    );
    // Tail hanging from the rump.
    limb(
        &mut mesh,
        [0.5, spec.back - 0.04, z0 + 0.02],
        [0.5, spec.leg_top * 0.6, 0.03],
        (0.03, 0.02),
        coat,
    );
    mesh
}

/// A sitting bird: a round body on the ground, a head up front with a beak, and a tail; no wings out.
fn sitting_bird(coat: Paint, beak: Paint) -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    body(&mut mesh, (0.0, 1.0), (0.0, 0.55), (0.05, 0.78), coat);
    // Tail tip raised at the back.
    loft(
        &mut mesh,
        &[
            [
                [0.45, 0.4, 0.0],
                [0.55, 0.4, 0.0],
                [0.55, 0.48, 0.0],
                [0.45, 0.48, 0.0],
            ],
            [
                [0.3, 0.2, 0.12],
                [0.7, 0.2, 0.12],
                [0.7, 0.45, 0.12],
                [0.3, 0.45, 0.12],
            ],
        ],
        coat,
        coat,
        coat,
    );
    // Neck and head.
    cuboid(&mut mesh, [0.35, 0.45, 0.62], [0.65, 0.75, 0.78], coat);
    cuboid(&mut mesh, [0.27, 0.7, 0.6], [0.73, 1.0, 0.88], coat);
    cuboid(&mut mesh, [0.38, 0.74, 0.88], [0.62, 0.84, 1.0], beak);
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    fn every_name() -> impl Iterator<Item = String> {
        ANIMAL_KINDS.iter().flat_map(|k| {
            ANIMAL_COLOURS
                .iter()
                .map(move |c| format!("animal:{k}:{c}"))
        })
    }

    fn corners(mesh: &OpenModelMesh) -> impl Iterator<Item = [f32; 3]> + '_ {
        mesh.triangles.iter().flat_map(|(c, _)| c.iter().copied())
    }

    #[test]
    fn every_animal_lies_in_the_unit_box() {
        for name in every_name() {
            let mesh = super::super::generator_mesh(&name).expect("a known animal has a mesh");
            assert!(mesh.triangles.len() >= 12, "{name}");
            assert_eq!(mesh.yaw_quarters, 0, "{name}");
            for c in corners(&mesh) {
                assert!(
                    c.iter().all(|v| (-1e-5..=1.0 + 1e-5).contains(v)),
                    "{name}: {c:?}"
                );
            }
        }
    }

    #[test]
    fn an_animal_stands_on_the_ground_nose_forward() {
        for name in every_name() {
            let mesh = mesh(&name).expect("animal");
            let low = corners(&mesh).map(|c| c[1]).fold(f32::MAX, f32::min);
            let front = corners(&mesh).map(|c| c[2]).fold(f32::MIN, f32::max);
            let top = corners(&mesh).map(|c| c[1]).fold(f32::MIN, f32::max);
            assert!(low.abs() < 1e-4, "{name} touches y = 0: {low}");
            assert!(
                (front - 1.0).abs() < 1e-4 && (top - 1.0).abs() < 1e-4,
                "{name} fills its box"
            );
        }
    }

    #[test]
    fn a_quadruped_has_four_feet() {
        for kind in ["large", "small", "low"] {
            let mesh = mesh(&format!("animal:{kind}:brown")).expect("animal");
            let mut quadrants = [false; 4];
            for [x, y, z] in corners(&mesh) {
                if y < 0.1 {
                    quadrants[usize::from(x > 0.5) * 2 + usize::from(z > 0.5)] = true;
                }
            }
            assert_eq!(quadrants, [true; 4], "{kind}");
        }
    }

    #[test]
    fn leg_lengths_follow_the_build() {
        let legs = |kind: &str| {
            let m = mesh(&format!("animal:{kind}:tan")).expect("animal");
            // The belly: the lowest body corner, outboard of the legs.
            m.triangles
                .iter()
                .flat_map(|(c, _)| c.iter())
                .filter(|c| c[0] < 0.1)
                .map(|c| c[1])
                .fold(f32::MAX, f32::min)
        };
        assert!(legs("large") >= 0.4 && legs("small") >= 0.4);
        assert!(legs("low") <= 0.3);
    }

    #[test]
    fn a_turn_suffix_turns_the_animal_about_y() {
        for name in every_name() {
            let plain = mesh(&name).expect("animal");
            let turned = mesh(&format!("{name}:z")).expect("turned animal");
            let mut expected = plain.clone();
            for (corners, _) in &mut expected.triangles {
                for c in corners.iter_mut() {
                    *c = [c[2], c[1], 1.0 - c[0]];
                }
            }
            assert_eq!(turned.triangles, expected.triangles, "{name}:z");
            let half = mesh(&format!("{name}:t")).expect("half-turned animal");
            assert_eq!(half.triangles.len(), plain.triangles.len(), "{name}:t");
        }
    }

    #[test]
    fn an_unknown_animal_has_no_mesh() {
        for name in [
            "animal:huge:tan",
            "animal:large:red",
            "animal:large",
            "animal:bird:tan:x",
            "animal:bird:grey:q",
            "vehicle:car:tan",
        ] {
            assert!(mesh(name).is_none(), "{name}");
        }
    }
}
