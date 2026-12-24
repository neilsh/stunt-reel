//! The film set's own markers (`PRODTOOL`): white frames and balls a film places by size.

use serde::Deserialize;

use crate::prelude::*;
use crate::solid::{Round, SideShading};

/// The production-tool recipe.
#[derive(Clone, Copy, Debug)]
pub struct ProdTool;

/// Which marker a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A rectangular ring of four bars.
    Frame,
    /// A smooth ball.
    Ball,
}

/// What a marker row says.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which marker it is.
    pub kind: Kind,
}

/// A frame bar's size as a share of the rectangle's shorter side.
const BAR: f32 = 0.01;
/// The most a frame bar may be, in metres.
const BAR_MAX: f32 = 0.05;

impl Recipe for ProdTool {
    const NAME: &'static str = "prod_tool";
    const FLOOR: u32 = 168;
    const FIT: FitMode = FitMode::Exact;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let Ok(bounds) = site.box3() else {
            return;
        };
        let mut budget = site.budget();
        match p.kind {
            Kind::Frame => {
                m.try_add(&mut budget, frame(bounds));
            }
            Kind::Ball => {
                m.try_add(&mut budget, ball(bounds));
            }
        }
    }
}

/// A closed ring round the rectangle the box's two longer axes span.
fn frame(bounds: Box3) -> Model {
    let mut model = Model::new();
    let order @ [thin, across, _] = axes(bounds.size());
    let bar = bar(bounds.size());
    let [_, lo_u, lo_v] = order.map(|axis| at(bounds.min(), axis));
    let [_, hi_u, hi_v] = order.map(|axis| at(bounds.max(), axis));
    // A level ring lies on the floor; an upright one is centred on its thin axis.
    let [near, far] = if thin == 1 {
        [0.0, bar]
    } else {
        let mid = at(bounds.center(), thin);
        [mid - bar / 2.0, mid + bar / 2.0]
    };
    for ([u0, u1], [v0, v1]) in [
        ([lo_u, hi_u], [lo_v, lo_v + bar]),
        ([lo_u, hi_u], [hi_v - bar, hi_v]),
        ([lo_u, lo_u + bar], [lo_v + bar, hi_v - bar]),
        ([hi_u - bar, hi_u], [lo_v + bar, hi_v - bar]),
    ] {
        let place = |t: f32, u: f32, v: f32| {
            std::array::from_fn(|axis| match axis {
                axis if axis == thin => t,
                axis if axis == across => u,
                _ => v,
            })
        };
        if let Ok(side) = Box3::try_new(place(near, u0, v0), place(far, u1, v1)) {
            model.add(Solid::box_(side), swatch::WHITE, Look::Flat);
        }
    }
    model
}

/// The `axis` part of `p`.
const fn at(p: [f32; 3], axis: usize) -> f32 {
    match axis {
        0 => p[0],
        1 => p[1],
        _ => p[2],
    }
}

/// The axes of a box of `size`: the thin one, then the two the frame spans.
fn axes(size: [f32; 3]) -> [usize; 3] {
    let [x, y, z] = size;
    if x <= y && x <= z {
        [0, 1, 2]
    } else if y <= z {
        [1, 0, 2]
    } else {
        [2, 0, 1]
    }
}

/// The bar's width and thickness in a box of `size`, in metres.
fn bar(size: [f32; 3]) -> f32 {
    let [_, u, v] = axes(size);
    (BAR * at(size, u).min(at(size, v))).min(BAR_MAX)
}

/// A white ball filling the box.
fn ball(bounds: Box3) -> Model {
    let half = bounds.size().map(|s| 0.5 * s);
    let round = Round {
        axis: Axis::Y,
        centre: bounds.center(),
        radii: [half[0], half[2]],
        sides: 12,
        turn: 0.0,
    };
    let stations: Vec<_> = (0..=8u8)
        .map(|k| {
            let a = std::f32::consts::PI * f32::from(k) / 8.0;
            [
                -half[1] * a.cos(),
                if k == 0 || k == 8 { 0.0 } else { a.sin() },
            ]
        })
        .collect();
    let mut model = Model::new();
    if let Ok(solid) = Solid::revolve(round, &stations, Caps::Neither, SideShading::Smooth) {
        model.add(solid, swatch::WHITE, Look::Gouraud);
    }
    model
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::solid::{dot, facet};
    use crate::testing::{CheckOpts, check_recipe, recipe_case};
    use stunt_core::world::OpenModelMesh;

    #[test]
    fn every_row_keeps_the_recipe_contract() {
        let cases = [
            recipe_case("frame", r#"{ kind = "frame" }"#),
            recipe_case("ball", r#"{ kind = "ball" }"#),
        ];
        check_recipe::<ProdTool>(
            &cases,
            &[(16, 0)],
            CheckOpts {
                fit: ProdTool::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    /// The mesh `kind` builds in a box of `size`.
    fn mesh(kind: Kind, size: [f32; 3]) -> OpenModelMesh {
        let site = Site {
            size,
            seed: 0,
            budget: 2000,
        };
        let mut m = Model::new();
        ProdTool::build(&Params { kind }, &site, &mut m);
        m.finish_with(size, ProdTool::FIT)
    }

    /// Whether a triangle of `mesh`, seen along the thin axis, covers `(a, b)` on the other two.
    fn covers(mesh: &OpenModelMesh, [_, u, v]: [usize; 3], a: f32, b: f32) -> bool {
        mesh.triangles.iter().any(|(corners, _)| {
            let [p, q, r] = corners.map(|c| [at(c, u) - a, at(c, v) - b]);
            let cross = |m: [f32; 2], n: [f32; 2]| m[0] * n[1] - m[1] * n[0];
            let sides = [cross(p, q), cross(q, r), cross(r, p)];
            sides.iter().all(|s| *s > 0.0) || sides.iter().all(|s| *s < 0.0)
        })
    }

    #[test]
    fn a_frame_is_a_closed_ring_round_an_open_middle() {
        // Level, upright on each thin axis, and large enough for the cap.
        for size in [
            [1.0, 0.1, 0.24],
            [24.94, 12.44, 0.1],
            [0.1, 0.24, 1.0],
            [0.1, 600.0, 600.0],
            [600.0, 600.0, 0.1],
        ] {
            let mesh = mesh(Kind::Frame, size);
            let order @ [thin, u, v] = axes(size);
            let bar = bar(size);
            let bounds = Box3::from_size(size).expect("a box");
            let range = |axis: usize| {
                let values = mesh
                    .triangles
                    .iter()
                    .flat_map(|(c, _)| c.map(|p| at(p, axis)));
                values.fold([f32::MAX, f32::MIN], |[a, b], x| [a.min(x), b.max(x)])
            };
            for axis in [u, v] {
                let [near, far] = range(axis);
                assert!(
                    (near - at(bounds.min(), axis)).abs() < 1e-4,
                    "{size:?}: {near}"
                );
                assert!(
                    (far - at(bounds.max(), axis)).abs() < 1e-4,
                    "{size:?}: {far}"
                );
            }
            let [near, far] = range(thin);
            assert!((far - near - bar).abs() < 1e-5, "{size:?}: {bar} thick");
            let foot = if thin == 1 {
                0.0
            } else {
                at(bounds.center(), thin) - bar / 2.0
            };
            assert!((near - foot).abs() < 1e-5, "{size:?}: starts at {near}");
            let [_, lo_u, lo_v] = order.map(|axis| at(bounds.min(), axis));
            let [_, hi_u, hi_v] = order.map(|axis| at(bounds.max(), axis));
            for s in [0.11, 0.37, 0.53, 0.83] {
                // Strictly inside the ring.
                for t in [0.13, 0.47, 0.71, 0.89] {
                    let a = lo_u + bar + s * (hi_u - lo_u - 2.0 * bar);
                    let b = lo_v + bar + t * (hi_v - lo_v - 2.0 * bar);
                    assert!(!covers(&mesh, order, a, b), "{size:?}: filled at {a}, {b}");
                }
                // Along the middle of each bar.
                let a = lo_u + s * (hi_u - lo_u);
                let b = lo_v + s * (hi_v - lo_v);
                for (a, b) in [
                    (a, lo_v + bar * 0.5),
                    (a, hi_v - bar * 0.5),
                    (lo_u + bar * 0.5, b),
                    (hi_u - bar * 0.5, b),
                ] {
                    assert!(covers(&mesh, order, a, b), "{size:?}: open at {a}, {b}");
                }
            }
        }
    }

    #[test]
    fn a_large_frame_has_five_centimetre_bars() {
        assert!((bar([600.0, 600.0, 0.1]) - 0.05).abs() < 1e-6);
    }

    #[test]
    fn the_ball_faces_away_from_its_centre() {
        let size = [2.0, 3.0, 4.0];
        let mesh = mesh(Kind::Ball, size);
        assert_eq!(mesh.triangles.len(), 168);
        let centre = Box3::from_size(size).expect("a box").center();
        for (corners, _) in &mesh.triangles {
            let offset = [0, 1, 2]
                .map(|axis| corners.iter().map(|c| c[axis]).sum::<f32>() / 3.0 - centre[axis]);
            assert!(
                dot(facet(*corners), offset) > 0.0,
                "inward face {corners:?}"
            );
        }
    }
}
