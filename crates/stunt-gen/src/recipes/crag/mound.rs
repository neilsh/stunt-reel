//! A low eight-sided rock mound over a dugout.

use crate::parts::rock::{Profile, Rock, prism, rock, tones};
use crate::prelude::*;
use crate::solid::{facing, taper_box};

/// Weathered brown concrete, picked by eye.
const CONCRETE: Colour = Colour::hex(0x72_62_52);
/// Khaki sandbag canvas, picked by eye.
const SANDBAG: Colour = Colour::hex(0x8c_7c_58);
/// Very dark brown doorway shadow, picked by eye.
const OPENING: Colour = Colour::hex(0x2a_1d_12);
/// Weathered vent metal, picked by eye.
const VENT: Colour = Colour::hex(0x55_58_4e);

/// The point at plan shares `[p, q]` and height share `h` in box `b`.
fn at(b: Box3, p: f32, q: f32, h: f32) -> [f32; 3] {
    b.point_at([1.0 - p, h, q])
}

/// A rectangular prism over plan shares `p0..p1` by `q0..q1`, from `foot` to `top`.
fn rect(b: Box3, p0: f32, p1: f32, q0: f32, q1: f32, foot: f32, top: f32) -> Solid {
    prism(b, &[[p0, q0], [p1, q0], [p1, q1], [p0, q1]], foot, top)
}

/// A six-sided prism about plan centre `[p, q]`, `radius` metres across, from `foot` to `top`.
fn hex(b: Box3, centre: [f32; 2], radius: f32, foot: f32, top: f32) -> Solid {
    let [pc, qc] = centre;
    let points: Vec<[f32; 2]> = (0..6)
        .map(|k| {
            let a = std::f32::consts::TAU * k as f32 / 6.0 + std::f32::consts::FRAC_PI_6;
            [
                pc + radius * a.cos() / b.width(),
                qc + radius * a.sin() / b.length(),
            ]
        })
        .collect();
    prism(b, &points, foot, top)
}

/// A block over plan shares `p` by `q` whose sides lean in from `h`'s foot to its top.
fn sloped(b: Box3, p: [f32; 2], q: [f32; 2], h: [f32; 2]) -> Solid {
    let lo = at(b, p[1], q[0], h[0]);
    let hi = at(b, p[0], q[1], h[1]);
    taper_box([0.12, 0.12, 0.12, 0.12], false).fit(lo, hi)
}

/// One bevelled sandbag over plan shares `p0..p1` by `q0..q1`, topped at `top`.
fn sandbag(b: Box3, p0: f32, p1: f32, q0: f32, q1: f32, top: f32) -> Solid {
    // `taper_box` sits in a unit box; fit it between the world corners (`p = 1` is `-x`).
    let lo = at(b, p1, q0, 0.0);
    let hi = at(b, p0, q1, top);
    taper_box([0.18, 0.18, 0.18, 0.18], false).fit(lo, hi)
}

/// A low faceted eight-sided dome of dark rock over a concrete dugout: the mound at height
/// 0.88 (crown 0.42, peak `[0.52, 0.56]`, domed), a concrete entrance slab at `p` 0.24..0.50,
/// `q` 0..0.16 (top 0.08), jambs and a lintel (top 0.52) at `q` 0.08..0.20 against the
/// mound's low-`q` face with a dark opening between them, a six-sided vent pipe from the
/// crown to exactly `h = 1.0` with a wider cap, and four khaki sandbags beside the doorway
/// at `p` 0.50..0.70, `q` 0.065..0.13 (top 0.18). Drawn whole within 200 triangles.
pub(super) fn draw(site: &Site, b: Box3, base: Colour, budget: &mut Budget, m: &mut Model) {
    // 1. The mound, toned in shades of the stone colour from its own stream.
    let mut rng = site.rng("mound");
    let solid = rock(
        b,
        &Rock {
            outline: &[
                [0.32, 0.10],
                [0.72, 0.10],
                [1.0, 0.36],
                [1.0, 0.74],
                [0.74, 1.0],
                [0.28, 1.0],
                [0.0, 0.74],
                [0.0, 0.36],
            ],
            peak: [0.52, 0.56],
            height: 0.88,
            foot: 0.0,
            crown: 0.42,
            profile: Profile::Domed,
        },
        &mut rng,
    );
    let mut child = Model::new();
    child.add_painted(solid.clone(), tones(&solid, base, &mut rng), Look::Flat);
    m.try_add(budget, child);

    // 2. The concrete entrance slab on the ground.
    m.try_add_solid(
        budget,
        rect(b, 0.24, 0.50, 0.0, 0.16, 0.0, 0.08),
        CONCRETE,
        Look::Flat,
    );

    // 3. The dugout doorway against the mound's low-q face, dark opening between the jambs.
    for (p0, p1) in [(0.28, 0.32), (0.42, 0.46)] {
        m.try_add_solid(
            budget,
            sloped(b, [p0, p1], [0.08, 0.20], [0.08, 0.40]),
            CONCRETE,
            Look::Flat,
        );
    }
    m.try_add_solid(
        budget,
        sloped(b, [0.28, 0.46], [0.08, 0.20], [0.40, 0.52]),
        CONCRETE,
        Look::Flat,
    );
    let panel = facing(
        &[
            at(b, 0.32, 0.11, 0.08),
            at(b, 0.42, 0.11, 0.08),
            at(b, 0.42, 0.11, 0.40),
            at(b, 0.32, 0.11, 0.40),
        ],
        [0.0, 0.0, -1.0],
    );
    m.try_add_solid(budget, panel, OPENING, Look::Flat);

    // 4. The vent pipe from the flat crown to exactly the top, with a slightly wider cap.
    m.try_add_solid(
        budget,
        hex(b, [0.52, 0.56], 0.35, 0.80, 0.94),
        VENT,
        Look::Flat,
    );
    m.try_add_solid(
        budget,
        hex(b, [0.52, 0.56], 0.44, 0.94, 1.0),
        VENT,
        Look::Flat,
    );

    // 5. Four khaki sandbags in a row beside the doorway, on the slab's higher-p side.
    for i in 0..4 {
        let p0 = 0.50 + 0.05 * i as f32;
        m.try_add_solid(
            budget,
            sandbag(b, p0, p0 + 0.046, 0.065, 0.13, 0.18),
            SANDBAG,
            Look::Flat,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recipes::crag::Crag;
    use crate::solid::facet;
    use crate::testing::{CheckOpts, check_recipe, recipe_case};

    #[test]
    fn mound_row_fills_its_box_within_its_budget() {
        let cases = [recipe_case(
            "mound",
            r#"{ kind = "mound", stone = "umber" }"#,
        )];
        check_recipe::<Crag>(
            &cases,
            &[(54, 2), (9, 2)],
            CheckOpts {
                fit: Crag::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    /// The mound drawn in its box at `budget` triangles, seed 0.
    fn built(budget: u32) -> Model {
        let site = Site {
            size: [16.0, 2.0, 14.0],
            seed: 0,
            budget,
        };
        let b = Box3::from_size(site.size).expect("a box");
        let mut m = Model::new();
        draw(&site, b, swatch::ROCK, &mut Budget(budget), &mut m);
        m
    }

    #[test]
    fn it_draws_whole_at_200_and_the_same_at_540_as_at_2000() {
        let whole = built(200).tris();
        assert!(whole > 0 && whole <= 200, "drawn whole at 200: {whole}");
        assert_eq!(built(540).tris(), whole, "same count at 540");
        assert_eq!(built(2000).tris(), whole, "same count at 2000");
    }

    #[test]
    fn it_reaches_every_side_and_exactly_the_top() {
        let b = Box3::from_size([16.0, 2.0, 14.0]).expect("a box");
        let got = built(540).bounds().expect("a model");
        for a in 0..3 {
            assert!(
                (got.min()[a] - b.min()[a]).abs() < 1e-5,
                "low side {a}: {:?}",
                got.min()
            );
            assert!(
                (got.max()[a] - b.max()[a]).abs() < 1e-5,
                "high side {a}: {:?}",
                got.max()
            );
        }
    }

    #[test]
    fn flat_tops_face_upward() {
        let b = Box3::from_size([16.0, 2.0, 14.0]).expect("a box");
        let pieces = [
            (
                rect(b, 0.24, 0.50, 0.0, 0.16, 0.0, 0.08),
                at(b, 0.0, 0.0, 0.08)[1],
            ),
            (
                sandbag(b, 0.50, 0.546, 0.065, 0.13, 0.18),
                at(b, 0.0, 0.0, 0.18)[1],
            ),
            (
                hex(b, [0.52, 0.56], 0.44, 0.94, 1.0),
                at(b, 0.0, 0.0, 1.0)[1],
            ),
        ];
        for (solid, top_y) in &pieces {
            let mut tops = 0;
            for face in &solid.faces {
                let corners = solid.corners(*face);
                if corners.iter().all(|c| (c[1] - top_y).abs() < 1e-6) {
                    tops += 1;
                    assert!(
                        facet(corners)[1] > 0.0,
                        "flat top at {top_y} faces downward: {corners:?}"
                    );
                }
            }
            assert!(tops > 0, "a flat top at {top_y}");
        }
    }

    #[test]
    fn the_opening_panel_faces_the_low_q_side() {
        let b = Box3::from_size([16.0, 2.0, 14.0]).expect("a box");
        let panel = facing(
            &[
                at(b, 0.32, 0.11, 0.08),
                at(b, 0.42, 0.11, 0.08),
                at(b, 0.42, 0.11, 0.40),
                at(b, 0.32, 0.11, 0.40),
            ],
            [0.0, 0.0, -1.0],
        );
        assert_eq!(panel.faces.len(), 2);
        for face in &panel.faces {
            assert!(facet(panel.corners(*face))[2] < 0.0, "panel faces -q");
        }
    }
}
