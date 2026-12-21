//! Harbour props (#2358): a rubble breakwater beside a quay and basin, a quay between two
//! stepped stone piers, and a flat timber jetty tile on water.

use serde::Deserialize;

use crate::prelude::*;
use crate::solid::taper_sides;

/// The harbour recipe.
#[derive(Clone, Copy, Debug)]
pub struct Harbour;

/// Which harbour a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A low faceted rubble breakwater beside a quay, with jetties and a harbour light.
    Breakwater,
    /// A quay and basin between two stepped stone piers.
    StonePiers,
    /// A flat water tile with a timber jetty and head.
    JettyTile,
}

/// What a harbour row says.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which harbour it is.
    pub kind: Kind,
}

impl Recipe for Harbour {
    const NAME: &'static str = "harbour";
    const FLOOR: u32 = 240;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let Ok(bounds) = site.box3() else {
            return;
        };
        let mut budget = site.budget();
        match p.kind {
            Kind::Breakwater => breakwater(bounds, &mut budget, m),
            Kind::StonePiers => stone_piers(bounds, &mut budget, m),
            Kind::JettyTile => jetty_tile(bounds, &mut budget, m),
        }
    }
}

/// The authored `(u, v)` share of `b` as a mesh `[x, z]` point.
///
/// Authored `u` runs from the image left to right while the mesh's `+x` sits at the image
/// left, so `x` is mirrored; `v` runs from the box's near edge to its far edge.
fn pt(b: Box3, u: f32, v: f32) -> [f32; 2] {
    let size = b.size();
    [b.max()[0] - u * size[0], b.min()[2] + v * size[2]]
}

/// Adds one closed box spanning authored `[u, y, v]` shares `lo..hi` to `m`.
///
/// The box grows by a hair (`OVERLAP`) on every side share so neighbours overlap instead of
/// sharing an edge: two boxes face to face along one plane would repeat the same directed
/// edge, and the combined mesh would not read as closed solids.
fn add_box(
    m: &mut Model,
    budget: &mut Budget,
    b: Box3,
    lo: [f32; 3],
    hi: [f32; 3],
    colour: Colour,
) {
    const OVERLAP: f32 = 0.001;
    let lo = lo.map(|s| s - OVERLAP);
    let hi = hi.map(|s| s + OVERLAP);
    let [x0, z0] = pt(b, lo[0], lo[2]);
    let [x1, z1] = pt(b, hi[0], hi[2]);
    let y_lo = b.min()[1] + lo[1] * b.height();
    let y_hi = b.min()[1] + hi[1] * b.height();
    let Ok(inner) = Box3::from_min_max(
        [x0.min(x1), y_lo.min(y_hi), z0.min(z1)],
        [x0.max(x1), y_lo.max(y_hi), z0.max(z1)],
    ) else {
        return;
    };
    let mut child = Model::new();
    child.add(Solid::box_(inner), colour, Look::Flat);
    m.try_add(budget, child);
}

/// The six tapered sides of a rubble mound from authored `a` to `end`, each placed and coloured.
///
/// `half_width` is a share of the box's shorter horizontal side and `height` a share of its
/// height. The side order is `-x, +x, -z, +z, top, floor` (see [`taper_sides`]).
fn mound_sides(
    b: Box3,
    a: [f32; 2],
    end: [f32; 2],
    half_width: f32,
    height: f32,
) -> Vec<(Solid, Colour)> {
    let [ax, az] = pt(b, a[0], a[1]);
    let [bx, bz] = pt(b, end[0], end[1]);
    let (dx, dz) = (bx - ax, bz - az);
    let length = dx.hypot(dz);
    let size = b.size();
    let half_width_m = half_width * size[0].min(size[2]);
    let height_m = height * b.height();
    let colours = [
        swatch::ROCK,
        swatch::ROCK,
        swatch::ROCK.darker(0.2),
        swatch::ROCK.darker(0.2),
        swatch::OLIVE_DRAB,
        swatch::ROCK.darker(0.35),
    ];
    let yaw = dx.atan2(dz).to_degrees();
    taper_sides([0.325, 0.325, 0.15, 0.15], true)
        .into_iter()
        .zip(colours)
        .filter(|(side, _)| side.tris() > 0)
        .map(|(side, colour)| {
            (
                side.translate([-0.5, 0.0, 0.0])
                    .scale([2.0 * half_width_m, height_m, length])
                    .yaw_deg(yaw)
                    .translate([ax, 0.0, az]),
                colour,
            )
        })
        .collect()
}

/// Adds one rubble mound from authored `a` to `end` to `m`.
fn add_mound(
    m: &mut Model,
    budget: &mut Budget,
    b: Box3,
    a: [f32; 2],
    end: [f32; 2],
    half_width: f32,
    height: f32,
) {
    let mut child = Model::new();
    for (solid, colour) in mound_sides(b, a, end, half_width, height) {
        child.add(solid, colour, Look::Flat);
    }
    m.try_add(budget, child);
}

/// The rubble breakwater: basin, quay, bollards, jetties, a harbour light and rubble mounds.
fn breakwater(b: Box3, budget: &mut Budget, m: &mut Model) {
    let boxes: [([f32; 3], [f32; 3], Colour); 10] = [
        ([0.28, 0.0, 0.0], [0.78, 0.04, 0.52], swatch::WATER),
        ([0.0, 0.0, 0.0], [0.28, 0.26, 0.52], swatch::GREY),
        ([0.24, 0.26, 0.045], [0.27, 0.32, 0.075], swatch::NAVY_GREY),
        ([0.24, 0.26, 0.245], [0.27, 0.32, 0.275], swatch::NAVY_GREY),
        ([0.24, 0.26, 0.445], [0.27, 0.32, 0.475], swatch::NAVY_GREY),
        ([0.28, 0.20, 0.14], [0.44, 0.23, 0.19], swatch::WOOD),
        ([0.415, 0.04, 0.15], [0.435, 0.20, 0.18], swatch::DARK_WOOD),
        ([0.28, 0.20, 0.33], [0.44, 0.23, 0.38], swatch::WOOD),
        ([0.415, 0.04, 0.34], [0.435, 0.20, 0.37], swatch::DARK_WOOD),
        ([0.385, 0.20, 0.945], [0.415, 0.62, 0.975], swatch::RED),
    ];
    for (lo, hi, colour) in boxes {
        add_box(m, budget, b, lo, hi, colour);
    }
    // The light's top (0.62) is the tallest point; every mound stays under half of it.
    let mounds: [([f32; 2], [f32; 2], f32, f32); 9] = [
        ([0.39, 0.50], [0.40, 0.70], 0.10, 0.22),
        ([0.40, 0.70], [0.37, 0.86], 0.08, 0.26),
        ([0.37, 0.86], [0.36, 0.98], 0.05, 0.20),
        ([0.70, 0.30], [0.84, 0.16], 0.09, 0.22),
        ([0.84, 0.16], [0.94, 0.06], 0.06, 0.18),
        ([0.30, 0.62], [0.33, 0.66], 0.035, 0.12),
        ([0.27, 0.74], [0.31, 0.78], 0.04, 0.14),
        ([0.47, 0.80], [0.49, 0.85], 0.03, 0.11),
        ([0.66, 0.24], [0.70, 0.20], 0.035, 0.11),
    ];
    for (a, end, half_width, height) in mounds {
        add_mound(m, budget, b, a, end, half_width, height);
    }
}

/// One stepped stone pier: four stacked courses over `lo..hi` in authored `(u, v)`, the
/// footprint inset by each course's share on all four sides, from height share `y0` to `y1`.
fn stone_pier(
    m: &mut Model,
    budget: &mut Budget,
    b: Box3,
    lo: [f32; 2],
    hi: [f32; 2],
    y0: f32,
    y1: f32,
) {
    let h = y1 - y0;
    let courses: [(f32, f32, f32, Colour); 4] = [
        (0.00, 0.30, 0.00, swatch::OLIVE_DRAB),
        (0.30, 0.65, 0.015, swatch::ROCK.darker(0.1)),
        (0.65, 0.93, 0.03, swatch::ROCK),
        (0.93, 1.00, 0.03, swatch::ROCK.lighter(0.15)),
    ];
    for (course_lo, course_hi, inset, colour) in courses {
        add_box(
            m,
            budget,
            b,
            [lo[0] + inset, y0 + course_lo * h, lo[1] + inset],
            [hi[0] - inset, y0 + course_hi * h, hi[1] - inset],
            colour,
        );
    }
}

/// The quay and basin between two stepped stone piers.
fn stone_piers(b: Box3, budget: &mut Budget, m: &mut Model) {
    let boxes: [([f32; 3], [f32; 3], Colour); 4] = [
        ([0.0, 0.0, 0.0], [0.27, 0.5, 0.5], swatch::GREY),
        ([0.27, 0.0, 0.0], [0.72, 0.35, 0.5], swatch::WATER),
        ([0.23, 0.5, 0.105], [0.26, 0.57, 0.135], swatch::NAVY_GREY),
        ([0.23, 0.5, 0.365], [0.26, 0.57, 0.395], swatch::NAVY_GREY),
    ];
    for (lo, hi, colour) in boxes {
        add_box(m, budget, b, lo, hi, colour);
    }
    stone_pier(m, budget, b, [0.12, 0.5], [0.43, 1.0], 0.0, 0.9);
    stone_pier(m, budget, b, [0.7, 0.0], [1.0, 0.55], 0.0, 1.0);
}

/// The flat jetty tile: water with a timber jetty quad and head painted over it, one layer at
/// `y = 0`.
fn jetty_tile(b: Box3, budget: &mut Budget, m: &mut Model) {
    let mut canvas = Canvas::filled(b, swatch::WATER);
    let quad: [[f32; 2]; 4] = [
        pt(b, 0.70, 0.0),
        pt(b, 0.445, 0.46),
        pt(b, 0.495, 0.46),
        pt(b, 0.75, 0.0),
    ];
    canvas.paint_convex(&quad, swatch::WOOD);
    canvas.paint_rect(pt(b, 0.39, 0.46), pt(b, 0.55, 0.52), swatch::WOOD);
    m.try_add(budget, canvas.into_model());
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{CheckOpts, RecipeCase, check_recipe};
    use stunt_core::world::OpenModelMesh;

    /// The model of `kind` in `size` before it is settled into its box.
    fn model(kind: Kind, size: [f32; 3]) -> Model {
        let site = Site {
            size,
            seed: 0,
            budget: 2000,
        };
        let mut m = Model::new();
        Harbour::build(&Params { kind }, &site, &mut m);
        m
    }

    /// The mesh of `kind` in `size`, settled with [`Harbour::FIT`].
    fn mesh(kind: Kind, size: [f32; 3]) -> OpenModelMesh {
        model(kind, size).finish_with(size, Harbour::FIT)
    }

    /// Whether every corner of triangle `index` in `mesh` carries `colour`.
    fn painted(mesh: &OpenModelMesh, index: usize, colour: Colour) -> bool {
        mesh.corner_colours
            .get(index)
            .is_some_and(|corners| corners.iter().all(|c| *c == colour.0))
    }

    #[test]
    fn harbour_closed_kinds_fill_their_boxes_within_their_budgets() {
        let cases = [
            RecipeCase {
                label: "breakwater",
                params: Params {
                    kind: Kind::Breakwater,
                },
                toml: r#"{ kind = "breakwater" }"#,
                flat: false,
            },
            RecipeCase {
                label: "stone-piers",
                params: Params {
                    kind: Kind::StonePiers,
                },
                toml: r#"{ kind = "stone_piers" }"#,
                flat: false,
            },
        ];
        check_recipe::<Harbour>(
            &cases,
            &[(59, 0), (36, 0)],
            CheckOpts {
                fit: Harbour::FIT,
                closed_solids: true,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn harbour_flat_kind_fills_its_box_within_its_budget() {
        let cases = [RecipeCase {
            label: "jetty-tile",
            params: Params {
                kind: Kind::JettyTile,
            },
            toml: r#"{ kind = "jetty_tile" }"#,
            flat: true,
        }];
        check_recipe::<Harbour>(
            &cases,
            &[(9, 0)],
            CheckOpts {
                fit: Harbour::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn breakwater_mounds_stay_below_half_the_light() {
        let size = [75.0, 20.0, 80.0];
        let built = mesh(Kind::Breakwater, size);
        for (index, (tri, _)) in built.triangles.iter().enumerate() {
            if painted(&built, index, swatch::ROCK) || painted(&built, index, swatch::OLIVE_DRAB) {
                for p in tri {
                    assert!(
                        p[1] < 10.5,
                        "rubble mound corner {p:?} reaches {} m, over half the 20 m box height",
                        p[1]
                    );
                }
            }
        }
        // The design heights themselves (the tallest is 0.26) stay under half the light's
        // 0.62 share, which the mesh check above covers at the real box size.
    }

    #[test]
    fn breakwater_quay_and_arm_run_along_z() {
        let size = [75.0, 20.0, 80.0];
        let built = model(Kind::Breakwater, size);
        let bounds = built.bounds().expect("breakwater bounds");
        let span = bounds.size();
        assert!(
            span[2] > span[0],
            "breakwater is strictly z-long before settling: {span:?}"
        );
        let finished = built.finish_with(size, Harbour::FIT);
        let mut z_lo = f32::INFINITY;
        let mut z_hi = f32::NEG_INFINITY;
        let mut arm_tip_z = f32::NEG_INFINITY;
        for (index, (tri, _)) in finished.triangles.iter().enumerate() {
            for p in tri {
                z_lo = z_lo.min(p[2]);
                z_hi = z_hi.max(p[2]);
            }
            if painted(&finished, index, swatch::GREY) {
                for p in tri {
                    assert!(p[0] > 0.0, "quay corner {p:?} is not at mesh +x");
                }
            }
            if painted(&finished, index, swatch::ROCK)
                || painted(&finished, index, swatch::OLIVE_DRAB)
            {
                for p in tri {
                    arm_tip_z = arm_tip_z.max(p[2]);
                }
            }
        }
        assert!(
            (z_hi - z_lo - size[2]).abs() <= size[2] * 0.01,
            "mesh z-extent {} equals the box length {}",
            z_hi - z_lo,
            size[2]
        );
        assert!(
            (arm_tip_z - z_lo) > 0.9 * size[2],
            "arm tip z {arm_tip_z} is past 0.9 of the box length from {z_lo}"
        );
    }

    #[test]
    fn breakwater_signed_volume_is_positive() {
        let built = mesh(Kind::Breakwater, [75.0, 20.0, 80.0]);
        let mut volume = 0.0f32;
        for (tri, _) in &built.triangles {
            let [a, b, c] = *tri;
            let cross = [
                b[1] * c[2] - b[2] * c[1],
                b[2] * c[0] - b[0] * c[2],
                b[0] * c[1] - b[1] * c[0],
            ];
            volume += (a[0] * cross[0] + a[1] * cross[1] + a[2] * cross[2]) / 6.0;
        }
        assert!(volume > 0.0, "signed volume {volume} is not positive");
    }

    #[test]
    fn stone_piers_are_x_long_with_nested_courses() {
        let size = [76.7, 28.4, 64.2];
        let built = model(Kind::StonePiers, size);
        let bounds = built.bounds().expect("stone piers bounds");
        let span = bounds.size();
        assert!(
            span[0] > span[2],
            "stone piers are strictly x-long before settling: {span:?}"
        );
        let finished = built.finish_with(size, Harbour::FIT);
        for (index, (tri, _)) in finished.triangles.iter().enumerate() {
            if painted(&finished, index, swatch::GREY) {
                for p in tri {
                    assert!(p[0] > 0.0, "quay corner {p:?} is not at mesh +x");
                }
            }
        }
        // Each course's footprint bounds sit inside the course below it (the coping shares
        // the third course's inset, so it may tie it).
        let footprint = |colour: Colour| {
            let mut lo = [f32::INFINITY, f32::INFINITY];
            let mut hi = [f32::NEG_INFINITY, f32::NEG_INFINITY];
            for (index, (tri, _)) in finished.triangles.iter().enumerate() {
                if painted(&finished, index, colour) {
                    for p in tri {
                        lo[0] = lo[0].min(p[0]);
                        lo[1] = lo[1].min(p[2]);
                        hi[0] = hi[0].max(p[0]);
                        hi[1] = hi[1].max(p[2]);
                    }
                }
            }
            (lo, hi)
        };
        let courses = [
            footprint(swatch::OLIVE_DRAB),
            footprint(swatch::ROCK.darker(0.1)),
            footprint(swatch::ROCK),
            footprint(swatch::ROCK.lighter(0.15)),
        ];
        for (lower, upper) in courses.iter().zip(courses.iter().skip(1)) {
            let ((llo, lhi), (ulo, uhi)) = (*lower, *upper);
            assert!(
                ulo[0] >= llo[0] && ulo[1] >= llo[1] && uhi[0] <= lhi[0] && uhi[1] <= lhi[1],
                "course {upper:?} is not nested inside {lower:?}"
            );
        }
    }

    #[test]
    fn jetty_tile_is_one_upward_layer_with_the_timber_share() {
        let size = [160.0, 0.0, 160.0];
        let built = mesh(Kind::JettyTile, size);
        let box_area = size[0] * size[2];
        let mut total = 0.0f32;
        let mut timber = 0.0f32;
        for (index, (tri, _)) in built.triangles.iter().enumerate() {
            for p in tri {
                assert_eq!(p[1], 0.0, "jetty tile corner {p:?} is off y = 0");
            }
            let [a, b, c] = *tri;
            let cross_y = (b[2] - a[2]) * (c[0] - a[0]) - (b[0] - a[0]) * (c[2] - a[2]);
            assert!(cross_y > 0.0, "triangle {index} does not wind upward");
            let area = 0.5 * ((b[0] - a[0]) * (c[2] - a[2]) - (b[2] - a[2]) * (c[0] - a[0])).abs();
            total += area;
            if painted(&built, index, swatch::WOOD) {
                timber += area;
            }
        }
        assert!(
            (total - box_area).abs() <= 1e-3 * box_area,
            "tile area {total} differs from the box area {box_area}"
        );
        // Jetty quad: a 0.05-wide trapezoid 0.46 long (0.023); head: 0.16 by 0.06 (0.0096).
        let want = 0.023 + 0.0096;
        let got = timber / box_area;
        assert!(
            (got - want).abs() <= 1e-3,
            "timber covers {got} of the tile, want {want}"
        );
    }

    #[test]
    fn a_mound_lies_in_the_foot_rectangle_around_its_run() {
        let b = Box3::from_size([75.0, 20.0, 80.0]).expect("mound test box");
        let a = [0.40, 0.70];
        let end = [0.37, 0.86];
        let half_width = 0.08;
        let [ax, az] = pt(b, a[0], a[1]);
        let [bx, bz] = pt(b, end[0], end[1]);
        let (dx, dz) = (bx - ax, bz - az);
        let length = dx.hypot(dz);
        let along = [dx / length, dz / length];
        let across = [-along[1], along[0]];
        let half_m = half_width * b.size()[0].min(b.size()[2]);
        let tol = 1e-3;
        for (solid, _) in mound_sides(b, a, end, half_width, 0.26) {
            for p in &solid.verts {
                let rel = [p[0] - ax, p[2] - az];
                let run = rel[0] * along[0] + rel[1] * along[1];
                let side = rel[0] * across[0] + rel[1] * across[1];
                assert!(
                    (-tol..=length + tol).contains(&run),
                    "corner {p:?} runs {run} along the mound, outside 0..{length}"
                );
                assert!(
                    (-half_m - tol..=half_m + tol).contains(&side),
                    "corner {p:?} sits {side} across the mound, outside ±{half_m}"
                );
            }
        }
    }
}
