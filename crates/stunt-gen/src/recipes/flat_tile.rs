//! Flat ground tiles (#2354): a grass field with a sand-rimmed pond and asphalt track, a
//! six-stripe threshold, two centre dashes and farmland with a farmstead (#2948),
//! painted in layers with [`Canvas`].

use serde::Deserialize;

use crate::prelude::*;

/// The flat tile recipe.
#[derive(Clone, Copy, Debug)]
pub struct FlatTile;

/// Which flat tile a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A grass field with a sand-rimmed pond and an asphalt track.
    PondField,
    /// Six white threshold stripes.
    Threshold,
    /// Two white centre dashes.
    CentreDashes,
    /// A patchwork of fields with a farmstead near the middle.
    Farmland,
}

/// What a flat tile row says.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which tile it is.
    pub kind: Kind,
}

impl Recipe for FlatTile {
    const NAME: &'static str = "flat_tile";
    const FLOOR: u32 = 200;
    const FIT: FitMode = FitMode::Exact;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let Ok(bounds) = site.box3() else {
            return;
        };
        let size = bounds.size();
        let (sx, sz) = (size[0], size[2]);
        let s = sx.min(sz);
        let mut c = Canvas::blank(bounds);
        match p.kind {
            Kind::PondField => {
                // Shares of the box's x and z. The prop sheet draws the mesh turned, so the tip
                // at the box's (0, 1) corner shows top right, like the game's.
                let egg = [
                    (0.0, 1.0),
                    (0.06, 0.78),
                    (0.22, 0.52),
                    (0.46, 0.28),
                    (0.70, 0.14),
                    (1.0, 0.21),
                    (1.0, 0.31),
                    (0.84, 0.60),
                    (0.62, 0.74),
                    (0.30, 0.94),
                ];
                let outline: Vec<[f32; 2]> = egg.iter().map(|&(u, v)| at(bounds, u, v)).collect();
                let Ok(profile) = Profile::poly(&outline) else {
                    return;
                };
                // The egg is convex, so paint its cleaned outline as one piece rather than
                // letting `paint_profile` ear-clip it into eight tessellating triangles.
                c.paint_convex(profile.points(), swatch::GRASS);
                let centre = at(bounds, 0.42, 0.58);
                c.paint_convex(&octagon(centre, 0.13 * s), swatch::SAND);
                c.paint_convex(&octagon(centre, 0.10 * s), swatch::WATER);
                let line = [
                    at(bounds, 0.44, 0.48),
                    at(bounds, 0.56, 0.20),
                    at(bounds, 0.62, 0.0),
                ];
                let path = Path::new(&line);
                c.strip(
                    &path,
                    (-0.01 * s, 0.01 * s),
                    (0.0, path.total_length()),
                    swatch::ASPHALT,
                );
            }
            Kind::Threshold => {
                for k in 0..=5u8 {
                    let v0 = 2.0 * f32::from(k) / 11.0;
                    let v1 = (2.0 * f32::from(k) + 1.0) / 11.0;
                    c.paint_rect(at(bounds, 0.0, v0), at(bounds, 1.0, v1), swatch::WHITE);
                }
            }
            Kind::Farmland => farmland(bounds, m),
            Kind::CentreDashes => {
                c.paint_rect(at(bounds, 0.0, 0.0), at(bounds, 0.375, 1.0), swatch::WHITE);
                c.paint_rect(at(bounds, 0.625, 0.0), at(bounds, 1.0, 1.0), swatch::WHITE);
            }
        }
        m.push(c.into_model());
        m.ground_swatches()
            .ground(GroundKind::Water, |c| c == swatch::WATER.0)
            // The farmland's pasture and yard; its crops keep their colour's look.
            .ground(GroundKind::Grass, |c| {
                c == swatch::FOLIAGE_DARK.0 || c == swatch::FOLIAGE_DARK.darker(0.25).0
            });
    }
}

/// A farmland patch as `[left, top, right, bottom]` in fourteenths of the box.
type Plot = [u8; 4];

/// The green pasture.
const PASTURE: [Plot; 14] = [
    [6, 0, 8, 2],
    [5, 2, 9, 5],
    [12, 3, 14, 5],
    [4, 5, 6, 6],
    [7, 5, 8, 6],
    [9, 5, 14, 6],
    [0, 6, 2, 8],
    [4, 6, 6, 7],
    [9, 6, 12, 7],
    [4, 7, 7, 9],
    [8, 8, 12, 10],
    [2, 9, 7, 12],
    [8, 10, 13, 13],
    [2, 12, 5, 14],
];

/// The ripe fields.
const WHEAT: [Plot; 12] = [
    [3, 1, 6, 2],
    [8, 1, 11, 2],
    [10, 2, 12, 5],
    [2, 3, 5, 5],
    [0, 5, 4, 6],
    [6, 5, 7, 6],
    [2, 6, 4, 8],
    [6, 6, 9, 7],
    [7, 7, 9, 8],
    [7, 8, 8, 12],
    [1, 8, 4, 9],
    [6, 12, 8, 13],
];

/// The darker stubble fields.
const STUBBLE: [Plot; 3] = [[2, 2, 5, 3], [9, 2, 10, 5], [12, 6, 13, 7]];

/// Adds the patchwork and, in the one cell the plots leave out, the farmstead.
///
/// The plots never overlap, so each gets a canvas of its own: one shared canvas would cut
/// every earlier plot along each later plot's edges.
fn farmland(bounds: Box3, m: &mut Model) {
    let share = |u: u8| f32::from(u) / 14.0;
    for (plots, colour) in [
        (&PASTURE[..], swatch::FOLIAGE_DARK),
        (&WHEAT[..], swatch::GOLD),
        (&STUBBLE[..], swatch::OCHRE),
    ] {
        for &[left, top, right, bottom] in plots {
            let mut c = Canvas::blank(bounds);
            c.paint_rect(
                at(bounds, share(left), share(top)),
                at(bounds, share(right), share(bottom)),
                colour,
            );
            m.push(c.into_model());
        }
    }
    // The farm's cell: the yard with its lane, then roofs (barn, house and two sheds).
    let mut c = Canvas::blank(bounds);
    for (left, top, right, bottom, colour) in [
        (share(8), share(5), share(9), share(6), swatch::FOLIAGE_DARK),
        (
            0.577,
            0.362,
            0.637,
            0.424,
            swatch::FOLIAGE_DARK.darker(0.25),
        ),
        (0.580, 0.390, 0.634, 0.401, swatch::DIRT),
        (0.582, 0.368, 0.608, 0.386, swatch::DARK_RED),
        (0.615, 0.370, 0.631, 0.386, swatch::WHITE),
        (0.581, 0.406, 0.597, 0.418, swatch::GREY),
        (0.615, 0.406, 0.631, 0.416, swatch::GREY),
    ] {
        c.paint_rect(at(bounds, left, top), at(bounds, right, bottom), colour);
    }
    m.push(c.into_model());
}

/// The XZ point at box share `(u, v)` of `bounds`.
fn at(bounds: Box3, u: f32, v: f32) -> [f32; 2] {
    let [sx, _, sz] = bounds.size();
    [(u - 0.5) * sx, (v - 0.5) * sz]
}

/// A regular octagon centred on `centre` with circumradius `radius`, in metres.
fn octagon(centre: [f32; 2], radius: f32) -> [[f32; 2]; 8] {
    std::array::from_fn(|k| {
        let angle = std::f32::consts::TAU * k as f32 / 8.0;
        [
            centre[0] + radius * angle.cos(),
            centre[1] + radius * angle.sin(),
        ]
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{CheckOpts, RecipeCase, check_recipe};
    use stunt_core::world::OpenModelMesh;

    /// One prop row's test data: kind, id, real `shapes.csv` box and `budget(tris, near)`.
    const ROWS: [(Kind, u16, [f32; 3], u32); 4] = [
        (Kind::Threshold, 0x0227, [20.0, 0.0, 10.5], 200),
        (Kind::PondField, 0x02AA, [1056.0, 0.0, 1472.0], 250),
        (Kind::Farmland, 0x0371, [1536.0, 0.0, 1536.0], 570),
        (Kind::CentreDashes, 0x05F6, [35.0, 0.0, 1.0], 200),
    ];

    /// The mesh of `kind` in `size` at `seed` with `budget`.
    fn mesh(kind: Kind, size: [f32; 3], seed: u32, budget: u32) -> OpenModelMesh {
        let site = Site { size, seed, budget };
        let mut m = Model::new();
        FlatTile::build(&Params { kind }, &site, &mut m);
        m.finish_with(size, FlatTile::FIT)
    }

    /// The box shares `(u, v)` of vertex `p` in `size`.
    fn share(p: [f32; 3], size: [f32; 3]) -> (f32, f32) {
        (p[0] / size[0] + 0.5, p[2] / size[2] + 0.5)
    }

    /// The cross product of `a -> b` and `a -> c` in XZ.
    fn xz_cross(a: [f32; 2], b: [f32; 2], c: [f32; 2]) -> f32 {
        (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
    }

    /// The solid colour covering `p` in `mesh`.
    fn colour_at(mesh: &OpenModelMesh, p: [f32; 2]) -> [u8; 3] {
        let mut found = None;
        for (index, (tri, _)) in mesh.triangles.iter().enumerate() {
            let q = tri.map(|v| [v[0], v[2]]);
            let area = xz_cross(q[0], q[1], q[2]);
            if area.abs() <= 1e-12 {
                continue;
            }
            let sign = if area > 0.0 { 1.0 } else { -1.0 };
            let inside = sign * xz_cross(q[0], q[1], p) >= -1e-4
                && sign * xz_cross(q[1], q[2], p) >= -1e-4
                && sign * xz_cross(q[2], q[0], p) >= -1e-4;
            if !inside {
                continue;
            }
            let colours = mesh
                .corner_colours
                .get(index)
                .expect("corner colours are aligned with triangles");
            assert!(
                colours.iter().all(|colour| *colour == colours[0]),
                "triangle {index} has one flat colour"
            );
            if let Some(existing) = found {
                assert_eq!(existing, colours[0], "triangles disagree at {p:?}");
            } else {
                found = Some(colours[0]);
            }
        }
        found.unwrap_or_else(|| panic!("no triangle covers {p:?}"))
    }

    #[test]
    fn flat_tile_fills_its_box_within_its_budget() {
        let cases = [
            RecipeCase {
                label: "farmland",
                params: Params {
                    kind: Kind::Farmland,
                },
                toml: r#"{ kind = "farmland" }"#,
                flat: true,
            },
            RecipeCase {
                label: "pond-field",
                params: Params {
                    kind: Kind::PondField,
                },
                toml: r#"{ kind = "pond_field" }"#,
                flat: true,
            },
            RecipeCase {
                label: "threshold",
                params: Params {
                    kind: Kind::Threshold,
                },
                toml: r#"{ kind = "threshold" }"#,
                flat: true,
            },
            RecipeCase {
                label: "centre-dashes",
                params: Params {
                    kind: Kind::CentreDashes,
                },
                toml: r#"{ kind = "centre_dashes" }"#,
                flat: true,
            },
        ];
        check_recipe::<FlatTile>(
            &cases,
            &[(57, 0), (25, 1), (8, 1), (4, 7)],
            CheckOpts {
                fit: FitMode::Exact,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn every_kind_fits_the_floor_budget() {
        for &(kind, _, size, budget) in &ROWS {
            let mesh = mesh(kind, size, 0, budget);
            let tris = u32::try_from(mesh.triangles.len()).expect("triangle count fits u32");
            assert!(
                tris <= FlatTile::FLOOR,
                "{kind:?} draws {tris} triangles over the floor {}",
                FlatTile::FLOOR
            );
            assert!(
                tris <= budget,
                "{kind:?} draws {tris} triangles over {budget}"
            );
        }
    }

    #[test]
    fn tiles_lie_on_the_ground() {
        for &(kind, id, size, budget) in &ROWS {
            let mesh = mesh(kind, size, u32::from(id), budget);
            assert!(
                mesh.lamps.is_empty(),
                "{kind:?} has no lamps, got {:?}",
                mesh.lamps
            );
            let [hx, _, hz] = [size[0] / 2.0, 0.0, size[2] / 2.0];
            for (tri, _) in &mesh.triangles {
                for p in tri {
                    assert_eq!(p[1], 0.0, "{kind:?} vertex {p:?} is off y = 0");
                    assert!(
                        p[0].abs() <= hx + 1e-3,
                        "{kind:?} vertex x {} outside ±{hx}",
                        p[0]
                    );
                    assert!(
                        p[2].abs() <= hz + 1e-3,
                        "{kind:?} vertex z {} outside ±{hz}",
                        p[2]
                    );
                }
            }
        }
    }

    #[test]
    fn pond_field_keeps_its_side_touches() {
        const EDGE: f32 = 1e-4;
        let &(_, id, size, budget) = ROWS
            .iter()
            .find(|&&(kind, ..)| kind == Kind::PondField)
            .expect("pond field row");
        let mesh = mesh(Kind::PondField, size, u32::from(id), budget);
        let mut corner = false;
        let mut right = Vec::new();
        let mut top = Vec::new();
        for (tri, _) in &mesh.triangles {
            for p in tri {
                let (u, v) = share(*p, size);
                let on_u_edge = u.abs() <= EDGE || (u - 1.0).abs() <= EDGE;
                let on_v_edge = v.abs() <= EDGE || (v - 1.0).abs() <= EDGE;
                if !(on_u_edge || on_v_edge) {
                    continue;
                }
                if u.abs() <= EDGE && (v - 1.0).abs() <= EDGE {
                    corner = true;
                } else if (u - 1.0).abs() <= EDGE && (0.21 - EDGE..=0.31 + EDGE).contains(&v) {
                    right.push(v);
                } else if v.abs() <= EDGE && (u - 0.62).abs() <= 0.02 + EDGE {
                    top.push(u);
                } else {
                    panic!("unexpected edge vertex ({u}, {v}) from {p:?}");
                }
            }
        }
        assert!(corner, "the tile keeps its (0, 1) corner");
        assert!(
            right.iter().any(|v| (v - 0.21).abs() <= EDGE)
                && right.iter().any(|v| (v - 0.31).abs() <= EDGE),
            "vertices on u = 1 lie between v = 0.21 and v = 0.31: {right:?}"
        );
        assert!(!top.is_empty(), "a vertex on v = 0 lies at u = 0.62 ± 0.02");
    }

    #[test]
    fn markings_reach_their_edges() {
        const EDGE: f32 = 1e-4;
        for &(kind, id, size, budget) in &ROWS {
            if kind == Kind::PondField {
                continue;
            }
            let mesh = mesh(kind, size, u32::from(id), budget);
            let mut edges = [false; 4];
            for (tri, _) in &mesh.triangles {
                for p in tri {
                    let (u, v) = share(*p, size);
                    edges[0] |= (u - 0.0).abs() <= EDGE;
                    edges[1] |= (u - 1.0).abs() <= EDGE;
                    edges[2] |= (v - 0.0).abs() <= EDGE;
                    edges[3] |= (v - 1.0).abs() <= EDGE;
                }
            }
            assert_eq!(
                edges, [true; 4],
                "{kind:?} reaches the u = 0, u = 1, v = 0 and v = 1 edges"
            );
        }
    }

    #[test]
    fn the_pond_is_water_in_sand_in_grass() {
        let &(_, _, size, _) = ROWS
            .iter()
            .find(|&&(kind, ..)| kind == Kind::PondField)
            .expect("pond field row");
        let bounds = Box3::from_size(size).expect("pond field box");
        let s = size[0].min(size[2]);
        let centre = at(bounds, 0.42, 0.58);
        let mesh = mesh(Kind::PondField, size, 0x02AA, 250);
        assert_eq!(colour_at(&mesh, centre), swatch::WATER.0, "pond centre");
        assert_eq!(
            colour_at(&mesh, [centre[0] + 0.115 * s, centre[1]]),
            swatch::SAND.0,
            "sand ring"
        );
        assert_eq!(
            colour_at(&mesh, [centre[0] + 0.20 * s, centre[1]]),
            swatch::GRASS.0,
            "grass field"
        );
    }
}
