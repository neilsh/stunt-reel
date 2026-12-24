//! The `animal:bird:<colour>` family (issue #2057): a low-poly sitting bird in a unit box, nose
//! toward `+z`, belly on `y = 0`; no game geometry.

use super::super::open_model_person::paint;
use super::scenery_ship::{orient, suffixes};
use super::{OpenModelMesh, Paint, cuboid, loft};

/// The coat colours an `animal:bird:<colour>` row may name: island palette ramps only.
const COLOURS: &[&str] = &["white", "grey", "black", "tan", "brown", "yellow"];

/// The mesh of an `animal:bird:<colour>` name, or `None` when it names no bird or colour.
/// A `:z` suffix quarter-turns it and a `:t` suffix half-turns it, as for ship sections, so
/// a row can put the face where the game shape's is.
pub(super) fn mesh(name: &str) -> Option<OpenModelMesh> {
    let (base, long_z, half) = suffixes(name);
    let mut mesh = unturned(base)?;
    orient(&mut mesh, long_z, half);
    Some(mesh)
}

/// The mesh of a bare `animal:bird:<colour>` name, facing `+z`.
fn unturned(name: &str) -> Option<OpenModelMesh> {
    let mut words = name.split(':');
    if words.next() != Some("animal") || words.next() != Some("bird") {
        return None;
    }
    let colour = words.next()?;
    if words.next().is_some() || !COLOURS.contains(&colour) {
        return None;
    }
    let beak = paint(if colour == "yellow" { "tan" } else { "yellow" })?;
    Some(sitting_bird(paint(colour)?, beak))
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
        COLOURS.iter().map(|c| format!("animal:bird:{c}"))
    }

    fn corners(mesh: &OpenModelMesh) -> impl Iterator<Item = [f32; 3]> + '_ {
        mesh.triangles.iter().flat_map(|(c, _)| c.iter().copied())
    }

    #[test]
    fn every_bird_sits_in_the_unit_box_nose_forward() {
        for name in every_name() {
            let mesh = super::super::generator_mesh(&name).expect("a known bird has a mesh");
            assert!(mesh.triangles.len() >= 12, "{name}");
            assert_eq!(mesh.yaw_quarters, 0, "{name}");
            for c in corners(&mesh) {
                assert!(
                    c.iter().all(|v| (-1e-5..=1.0 + 1e-5).contains(v)),
                    "{name}: {c:?}"
                );
            }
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
    fn a_turn_suffix_turns_the_bird_about_y() {
        for name in every_name() {
            let plain = mesh(&name).expect("bird");
            let turned = mesh(&format!("{name}:z")).expect("turned bird");
            let mut expected = plain.clone();
            for (corners, _) in &mut expected.triangles {
                for c in corners.iter_mut() {
                    *c = [c[2], c[1], 1.0 - c[0]];
                }
            }
            assert_eq!(turned.triangles, expected.triangles, "{name}:z");
            let half = mesh(&format!("{name}:t")).expect("half-turned bird");
            assert_eq!(half.triangles.len(), plain.triangles.len(), "{name}:t");
        }
    }

    #[test]
    fn an_unknown_bird_has_no_mesh() {
        for name in [
            "animal:large:tan",
            "animal:bird:red",
            "animal:bird",
            "animal:bird:tan:x",
            "animal:bird:grey:q",
            "vehicle:car:tan",
        ] {
            assert!(mesh(name).is_none(), "{name}");
        }
    }
}
