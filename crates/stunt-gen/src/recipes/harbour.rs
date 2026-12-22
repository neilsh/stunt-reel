//! Harbour props (#2358): a rubble breakwater beside a quay and basin, drawn with less detail
//! on a smaller budget, and a flat timber jetty tile on water.

use serde::Deserialize;

use crate::prelude::*;
use crate::solid::{Caps, SideShading, dot, facet, taper_sides};

/// The harbour recipe.
#[derive(Clone, Copy, Debug)]
pub struct Harbour;

/// Which harbour a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A low faceted rubble breakwater beside a quay, with jetties and a harbour light.
    Breakwater,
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

// The modern look paints windows on vertical faces in palette entries 36-58. These greys
// snap outside that range on the island palette, where `swatch::GREY`, `swatch::NAVY_GREY` and
// the darkened or lightened `swatch::ROCK` they stand in for snap inside it.

/// The quay.
const QUAY_STONE: Colour = Colour::hex(0x93_9d_b1);

/// The quay's bollards.
const BOLLARD: Colour = Colour::hex(0x4a_54_62);

/// The darker rock facets.
const ROCK_SHADE: Colour = Colour::hex(0x82_8b_a1);

/// The darkest rock facets and the boulders' shaded sides.
const ROCK_DARK: Colour = Colour::hex(0x76_7e_95);

/// The lighter rock facets.
const ROCK_LIGHT: Colour = Colour::hex(0xa6_b0_c5);

impl Recipe for Harbour {
    const NAME: &'static str = "harbour";
    const FLOOR: u32 = 108;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let Ok(bounds) = site.box3() else {
            return;
        };
        let mut budget = site.budget();
        match p.kind {
            Kind::Breakwater => breakwater(bounds, &mut budget, m),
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
        ROCK_DARK,
        ROCK_DARK,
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

/// The breakwater arm's stations from the basin to its tip: authored `(u, v)`, half width as a
/// share of the box's shorter side, height as a share of the box's height, and how far the crest
/// sits off the centre line as a share of the half width.
const ARM: [([f32; 2], f32, f32, f32); 5] = [
    ([0.39, 0.50], 0.125, 0.19, 0.20),
    ([0.37, 0.64], 0.085, 0.28, -0.30),
    ([0.41, 0.76], 0.095, 0.17, 0.25),
    ([0.37, 0.88], 0.055, 0.24, -0.15),
    ([0.385, 0.99], 0.030, 0.10, 0.0),
];

/// The rubble heap across the basin's mouth, in [`ARM`]'s terms.
const HEAP: [([f32; 2], f32, f32, f32); 3] = [
    ([0.68, 0.31], 0.045, 0.11, 0.0),
    ([0.82, 0.19], 0.135, 0.24, -0.25),
    ([0.95, 0.06], 0.045, 0.13, 0.2),
];

/// One faceted rubble ridge lofted through `stations`, each facet its own shade of rock and a
/// few upper ones mossed.
fn add_ridge<const N: usize>(
    m: &mut Model,
    budget: &mut Budget,
    b: Box3,
    stations: &[([f32; 2], f32, f32, f32); N],
) {
    let size = b.size();
    let scale = size[0].min(size[2]);
    let centres = stations.map(|(at, ..)| pt(b, at[0], at[1]));
    let rings: Vec<Vec<[f32; 3]>> = stations
        .iter()
        .zip(centres)
        .enumerate()
        .map(|(k, (&(_, half_width, height, crest), [x, z]))| {
            let at = |i: usize| centres.get(i).copied().unwrap_or([x, z]);
            let [px, pz] = at(k.saturating_sub(1));
            let [nx, nz] = at(k + 1);
            let length = (nx - px).hypot(nz - pz);
            let across = [(nz - pz) / length, (px - nx) / length];
            let w = half_width * scale;
            let h = height * b.height();
            [
                (-1.0, 0.0),
                (-0.65, 0.6),
                (crest, 1.0),
                (0.6, 0.5),
                (1.0, 0.0),
            ]
            .map(|(s, t)| [x + across[0] * s * w, t * h, z + across[1] * s * w])
            .to_vec()
        })
        .collect();
    let Ok(ridge) = Solid::loft(&rings, Caps::Both, SideShading::Faceted) else {
        return;
    };
    let shades = [swatch::ROCK, ROCK_SHADE, ROCK_LIGHT, ROCK_DARK];
    let mut child = Model::new();
    for (index, &face) in ridge.faces.iter().enumerate() {
        let normal = facet(ridge.corners(face));
        let up = normal[1] / dot(normal, normal).sqrt().max(f32::EPSILON);
        let colour = if up > 0.5 && (index * 7) % 11 < 2 {
            swatch::OLIVE_DRAB
        } else {
            shades
                .iter()
                .copied()
                .cycle()
                .nth(index)
                .unwrap_or(swatch::ROCK)
        };
        let solid = Solid {
            verts: ridge.verts.clone(),
            faces: vec![face],
        };
        child.add(solid, colour, Look::Flat);
    }
    m.try_add(budget, child);
}

/// The rubble breakwater: basin, quay, rubble and harbour light, then jetties, bollards and
/// boulders while the budget lasts, so a far stand-in's smaller budget sheds the last of them.
fn breakwater(b: Box3, budget: &mut Budget, m: &mut Model) {
    add_box(
        m,
        budget,
        b,
        [0.28, 0.0, 0.0],
        [0.78, 0.04, 0.52],
        swatch::WATER,
    );
    add_box(
        m,
        budget,
        b,
        [0.0, 0.0, 0.0],
        [0.28, 0.26, 0.52],
        QUAY_STONE,
    );
    add_ridge(m, budget, b, &ARM);
    add_ridge(m, budget, b, &HEAP);
    // The light's top (0.62) is the tallest point; the rubble stays under half of it.
    add_box(
        m,
        budget,
        b,
        [0.385, 0.0, 0.945],
        [0.415, 0.62, 0.975],
        swatch::RED,
    );
    let details: [([f32; 3], [f32; 3], Colour); 7] = [
        ([0.28, 0.20, 0.14], [0.44, 0.23, 0.19], swatch::WOOD),
        ([0.415, 0.04, 0.15], [0.435, 0.20, 0.18], swatch::DARK_WOOD),
        ([0.28, 0.20, 0.33], [0.44, 0.23, 0.38], swatch::WOOD),
        ([0.415, 0.04, 0.34], [0.435, 0.20, 0.37], swatch::DARK_WOOD),
        ([0.24, 0.26, 0.045], [0.27, 0.32, 0.075], BOLLARD),
        ([0.24, 0.26, 0.245], [0.27, 0.32, 0.275], BOLLARD),
        ([0.24, 0.26, 0.445], [0.27, 0.32, 0.475], BOLLARD),
    ];
    for (lo, hi, colour) in details {
        add_box(m, budget, b, lo, hi, colour);
    }
    let boulders: [([f32; 2], [f32; 2], f32, f32); 4] = [
        ([0.29, 0.60], [0.32, 0.64], 0.035, 0.12),
        ([0.28, 0.77], [0.32, 0.81], 0.04, 0.14),
        ([0.46, 0.83], [0.48, 0.88], 0.03, 0.11),
        ([0.66, 0.24], [0.70, 0.20], 0.035, 0.11),
    ];
    for (a, end, half_width, height) in boulders {
        add_mound(m, budget, b, a, end, half_width, height);
    }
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
        model_within(kind, size, 2000)
    }

    /// The model of `kind` in `size` at `budget`.
    fn model_within(kind: Kind, size: [f32; 3], budget: u32) -> Model {
        let site = Site {
            size,
            seed: 0,
            budget,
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
        let cases = [RecipeCase {
            label: "breakwater",
            params: Params {
                kind: Kind::Breakwater,
            },
            toml: r#"{ kind = "breakwater" }"#,
            flat: false,
        }];
        check_recipe::<Harbour>(
            &cases,
            &[(59, 0), (36, 0), (15, 0)],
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
            if !painted(&built, index, swatch::RED) && !painted(&built, index, BOLLARD) {
                for p in tri {
                    assert!(
                        p[1] < 10.0,
                        "corner {p:?} reaches {} m, over half the 20 m box height",
                        p[1]
                    );
                }
            }
        }
        // The tallest design height, `ARM`'s 0.28, stays under half the light's 0.62 share.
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
            if painted(&finished, index, QUAY_STONE) {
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
    fn a_far_budget_keeps_the_harbour_and_sheds_only_boulders() {
        let size = [75.0, 20.0, 80.0];
        let near = model_within(Kind::Breakwater, size, 360);
        let far = model_within(Kind::Breakwater, size, 200);
        assert_eq!(near.tris(), 240);
        assert_eq!(far.tris(), 192);
        let far = far.finish_with(size, Harbour::FIT);
        for colour in [
            swatch::WATER,
            QUAY_STONE,
            swatch::ROCK,
            swatch::RED,
            swatch::WOOD,
        ] {
            assert!(
                (0..far.triangles.len()).any(|index| painted(&far, index, colour)),
                "the far stand-in lost {colour:?}"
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
