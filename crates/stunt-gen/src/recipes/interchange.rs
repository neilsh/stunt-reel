//! The interchange recipe (#2337): a slip road climbing a grass bank to a railed bridge
//! over a local road, with a branch bank peeling away and flat edge roads on the ground.
//!
//! Every value is chosen by eye from the prop's box shape; nothing is read from the game
//! faces. The short side `S` of the box sets every width in metres. A z-long box is the
//! x-long design reflected across its box's anti-diagonal, done by mapping the input
//! points (in the conceptual x-long frame) before any piece is built, so winding stays
//! right and rails and road offsets are built after the mapping.
//!
//! Piece order for the budget (`try_add` drops later pieces first): banks and roads
//! (the outline), then the parapets, then the marks. Between the two plateau stations
//! the slip road has no bank under it: that span is a bridge over the local road.

use serde::Deserialize;

use crate::parts::railing::{Railing, railing};
use crate::parts::ramp::{Bank, Flanks, Marks, Station, bank, road, road_marks};
use crate::prelude::*;

/// The interchange recipe.
#[derive(Clone, Copy, Debug)]
pub struct Interchange;

/// Which interchange structure a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A slip road climbing its bank to a railed bridge over a local road.
    SlipQuadrant,
}

/// What an interchange row says.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which interchange structure it is.
    pub kind: Kind,
}

/// A design point: box shares `(x, z)` in the conceptual x-long frame and the bank top
/// there as a share of the box height.
type Point = (f32, f32, f32);

/// The slip road's climb: low at the open end `P0`, up to the `P3`/`P4` plateau the
/// bridge spans between, then down `P5` and `P6` to the open end `P7`.
///
/// The open ends line up with the game shape's, placed by eye from its prop sheet (the
/// roads meeting other pieces' roads there): the slip road enters across `x` share
/// 0.805 and leaves on the `z` share 0.30 line, with the branch and the local road.
const P0: Point = (0.805, 0.895, 0.03);
const P1: Point = (0.70, 0.895, 0.25);
const P2: Point = (0.59, 0.86, 0.50);
const P3: Point = (0.48, 0.78, 0.75);
const P4: Point = (0.36, 0.66, 0.75);
const P5: Point = (0.28, 0.52, 0.50);
const P6: Point = (0.207, 0.40, 0.25);
const P7: Point = (0.207, 0.30, 0.03);
/// The branch peeling away from `P4` to its own open end on the same line.
const B1: Point = (0.36, 0.50, 0.50);
const B2: Point = (0.305, 0.40, 0.25);
const B3: Point = (0.305, 0.30, 0.03);

/// The slip road's stations, `P0` through `P7`.
const SLIP: [Point; 8] = [P0, P1, P2, P3, P4, P5, P6, P7];
/// The branch's stations, from `P4`.
const BRANCH: [Point; 4] = [P4, B1, B2, B3];

/// The road surface stands this share of the height above its bank top.
const ROAD_LIFT: f32 = 0.05;
/// The slip road's thickness, as a share of the height (its surface is the bank top plus
/// the lift, so the road slab's underside sits on the bank top).
const ROAD_THICK: f32 = 0.05;
/// The flat edge and local roads' thickness, as a share of the height.
const FLAT_THICK: f32 = 0.01;
/// The local road's `x` share: straight along `z` under the bridge span.
const LOCAL_X: f32 = 0.43;
/// The plateau bank top, as a share of the height: what the bank `run` is sized on.
const PLATEAU: f32 = 0.75;

/// How a site's box maps a conceptual point to plan metres, centred in the box.
struct Frame {
    /// The box width `x`, metres.
    width: f32,
    /// The box length `z`, metres.
    depth: f32,
    /// The box height `y`, metres.
    height: f32,
    /// Whether the box is z-long (`size[2] > size[0]`).
    z_long: bool,
    /// The short side of the box, metres.
    short: f32,
}

impl Frame {
    /// The frame of `site`, or `None` when the site's box is not a real box.
    fn of(site: &Site) -> Option<Self> {
        let bounds = site.box3().ok()?;
        let [width, height, depth] = bounds.size();
        Some(Self {
            width,
            depth,
            height,
            z_long: depth > width,
            short: width.min(depth),
        })
    }

    /// The plan position `[x, z]`, metres centred in the box, of box shares `(sx, sz)` in
    /// the conceptual x-long frame. A z-long box reflects the point across the
    /// anti-diagonal: `(X, Z) -> (S - Z, L - X)` in its own `S x L` frame, using the
    /// site's real extents.
    fn plan(&self, sx: f32, sz: f32) -> [f32; 2] {
        let (long, short) = if self.z_long {
            (self.depth, self.width)
        } else {
            (self.width, self.depth)
        };
        let (x, z) = (sx * long, sz * short);
        let (mx, mz) = if self.z_long {
            (short - z, long - x)
        } else {
            (x, z)
        };
        [mx - self.width / 2.0, mz - self.depth / 2.0]
    }

    /// The station of `point` with its top at `top_share` of the height.
    fn station(&self, point: Point, top_share: f32) -> Station {
        Station {
            at: self.plan(point.0, point.1),
            top: top_share * self.height,
        }
    }

    /// The bank stations of `points`, tops at each point's own bank top.
    fn bank_stations(&self, points: &[Point]) -> Vec<Station> {
        points.iter().map(|&p| self.station(p, p.2)).collect()
    }

    /// A flat station at box shares `(sx, sz)` with top 0.
    fn flat_station(&self, sx: f32, sz: f32) -> Station {
        Station {
            at: self.plan(sx, sz),
            top: 0.0,
        }
    }
}

impl Recipe for Interchange {
    const NAME: &'static str = "interchange";
    const FLOOR: u32 = 200;
    const FIT: FitMode = FitMode::Stretch;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let Some(frame) = Frame::of(site) else {
            return;
        };
        let mut budget = site.budget();
        match p.kind {
            Kind::SlipQuadrant => slip_quadrant(&frame, &mut budget, m),
        }
    }

    fn check(p: &Params) -> Result<(), RecipeError> {
        match p.kind {
            Kind::SlipQuadrant => Ok(()),
        }
    }
}

/// Builds the slip quadrant into `m`, spending from `budget` in piece order: the banks
/// and roads first, then the parapets, then the marks.
fn slip_quadrant(frame: &Frame, budget: &mut Budget, m: &mut Model) {
    let s = frame.short;
    let h = frame.height;
    // The bank: a 0.05 S half top, its foot spreading 0.10 S beyond the top at the
    // plateau height, both flanks sloping with no knee.
    let spec = Bank {
        half_top: 0.05 * s,
        run: 0.10 * s / (PLATEAU * h),
        knee: 0.0,
        knee_run: 0.0,
        flanks: Flanks::Both,
        lip: 0.03 * h,
    };
    // 1. The bank up, `P0` to the plateau at `P3`.
    m.try_add(
        budget,
        bank(&frame.bank_stations(&SLIP[..4]), spec, swatch::GRASS),
    );
    // 2. The bank down, from the plateau at `P4` to `P7`. Between `P3` and `P4` there is
    // no bank: the slip road bridges over the local road.
    m.try_add(
        budget,
        bank(&frame.bank_stations(&SLIP[4..]), spec, swatch::GRASS),
    );
    // 3. The branch bank, peeling away from `P4`.
    m.try_add(
        budget,
        bank(&frame.bank_stations(&BRANCH), spec, swatch::GRASS),
    );

    // The slip road's underside sits on the bank tops, so its surface is the bank top
    // plus the lift; the marks take that surface.
    let slip_half = 0.04 * s;
    let slip_under: Vec<Station> = SLIP.iter().map(|&p| frame.station(p, p.2)).collect();
    let slip_surface: Vec<Station> = SLIP
        .iter()
        .map(|&p| frame.station(p, p.2 + ROAD_LIFT))
        .collect();
    // 4. The slip road, `P0` through `P7`.
    m.try_add(
        budget,
        road(&slip_under, slip_half, ROAD_THICK * h, swatch::ROAD),
    );
    // 5. The branch road, from `P4`.
    let branch_under: Vec<Station> = BRANCH.iter().map(|&p| frame.station(p, p.2)).collect();
    m.try_add(
        budget,
        road(&branch_under, slip_half, ROAD_THICK * h, swatch::ROAD),
    );
    // 6-8. The flat roads on the ground, each ending square: the highway along `+z`
    // (jogging in from the `+x` edge) into the local road, the highway along `-x`
    // (jogging to the corner), and the local road passing under the bridge span down to
    // the `z` share 0.30 line where the slip road and branch also end.
    let highway_half = 0.02 * s;
    let flat_thick = FLAT_THICK * h;
    let flat = |points: &[(f32, f32)], half: f32, m: &mut Model, budget: &mut Budget| {
        let path: Vec<Station> = points
            .iter()
            .map(|&(x, z)| frame.flat_station(x, z))
            .collect();
        m.try_add(budget, road(&path, half, flat_thick, swatch::ROAD));
    };
    flat(
        &[
            (1.0, 0.935),
            (0.95, 0.935),
            (0.915, 0.975),
            (LOCAL_X, 0.975),
        ],
        highway_half,
        m,
        budget,
    );
    flat(
        &[(0.05, 0.935), (0.05, 0.10), (0.01, 0.02)],
        highway_half,
        m,
        budget,
    );
    flat(&[(LOCAL_X, 0.975), (LOCAL_X, 0.30)], 0.037 * s, m, budget);

    // 9. Parapets on both edges of the bridge span `P3` to `P4`, standing on the road
    // surface (0.80 H) so their tops reach the box top (1.0 H): the tallest piece.
    // The full railing (posts a third of the span apart, two rails) is tried first; a
    // row too tight for it gets corner posts and one rail, so the bridge keeps a rail
    // and the stretch fit keeps its tallest piece.
    let (a, b) = (frame.plan(P3.0, P3.1), frame.plan(P4.0, P4.1));
    let d = [b[0] - a[0], b[1] - a[1]];
    let len = d[0].hypot(d[1]);
    if len > 0.0 {
        let perp = [-d[1] / len, d[0] / len];
        let base_y = (PLATEAU + ROAD_LIFT) * h;
        let parapets = |spec: Railing| {
            let mut model = Model::new();
            for sign in [1.0f32, -1.0] {
                let edge = |p: [f32; 2]| {
                    [
                        p[0] + sign * perp[0] * slip_half,
                        base_y,
                        p[1] + sign * perp[1] * slip_half,
                    ]
                };
                model.push(railing(
                    Path::new(&[edge(a), edge(b)]),
                    spec,
                    swatch::CONCRETE,
                ));
            }
            model
        };
        let full = Railing {
            post_spacing: len / 3.0,
            ..Railing::new(0.20 * h)
        };
        let light = Railing {
            post_spacing: 0.0,
            rails: 1,
            ..Railing::new(0.20 * h)
        };
        if !m.try_add(budget, parapets(full)) {
            m.try_add(budget, parapets(light));
        }
    }

    // 10. The slip road's marks, with whatever budget is left: edge lines and centre
    // dashes, both white (gold read as planks in film frames).
    let marks = Marks {
        edge: swatch::WHITE,
        centre: swatch::WHITE,
        inset: 0.006 * s,
        width: 0.003 * s,
        dash: 0.05 * s,
        gap: 0.05 * s,
        proud: 0.01,
    };
    m.try_add(
        budget,
        road_marks(&slip_surface, slip_half, marks, budget.left()),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{CheckOpts, check_recipe, recipe_case};
    use stunt_core::world::OpenModelMesh;

    /// The slip quadrant row.
    const SLIP_ROW: &str = r#"{ kind = "slip_quadrant" }"#;
    /// The 0x0454 site: x-long, 102 by 3 by 60.
    const X_LONG: [f32; 3] = [102.0, 3.0, 60.0];
    /// The 0x045C site: z-long, 60 by 3 by 102.
    const Z_LONG: [f32; 3] = [60.0, 3.0, 102.0];

    #[test]
    fn interchange_fills_its_box_within_its_budget() {
        let cases = [
            recipe_case("slip-quadrant-0454", SLIP_ROW),
            recipe_case("slip-quadrant-0455", SLIP_ROW),
            recipe_case("slip-quadrant-045C", SLIP_ROW),
        ];
        check_recipe::<Interchange>(
            &cases,
            &[(44, 0), (35, 0), (44, 0)],
            CheckOpts {
                fit: Interchange::FIT,
                closed_solids: true,
                allow_empty: false,
            },
        );
    }

    /// A site of `size` with `budget` triangles and seed zero.
    fn site(size: [f32; 3], budget: u32) -> Site {
        Site {
            size,
            seed: 0,
            budget,
        }
    }

    /// The mesh of the slip quadrant built directly at `size`, unstretched, so the
    /// design heights and shares read back as built.
    fn exact_mesh(size: [f32; 3], budget: u32) -> OpenModelMesh {
        let params = Params {
            kind: Kind::SlipQuadrant,
        };
        let site = site(size, budget);
        let mut m = Model::new();
        Interchange::build(&params, &site, &mut m);
        m.finish_with(size, FitMode::Exact)
    }

    /// The share of `p` along `axis` in a box of `size` (x and z centred).
    fn fraction(p: [f32; 3], size: [f32; 3], axis: usize) -> f32 {
        (p[axis] + size[axis] / 2.0) / size[axis]
    }

    /// The highest corner of `mesh` painted `colour`, as a share of `height`.
    fn highest(mesh: &OpenModelMesh, colour: Colour, height: f32) -> Option<f32> {
        let mut best: Option<f32> = None;
        for (index, (corners, _)) in mesh.triangles.iter().enumerate() {
            let Some(colours) = mesh.corner_colours.get(index) else {
                continue;
            };
            if !colours.contains(&colour.0) {
                continue;
            }
            for p in corners {
                let share = p[1] / height;
                best = Some(best.map_or(share, |b: f32| b.max(share)));
            }
        }
        best
    }

    #[test]
    fn the_slip_road_climbs_its_bank_to_a_railed_bridge() {
        let mesh = exact_mesh(X_LONG, 2000);
        let h = X_LONG[1];
        let road = highest(&mesh, swatch::ROAD, h).expect("a road corner");
        assert!(road >= 0.78, "highest road corner at {road} H");
        let grass = highest(&mesh, swatch::GRASS, h).expect("a grass corner");
        assert!(
            (0.73..=0.77).contains(&grass),
            "highest grass corner at {grass} H"
        );
        let concrete = highest(&mesh, swatch::CONCRETE, h).expect("a concrete corner");
        assert!(concrete >= 0.97, "highest concrete corner at {concrete} H");
    }

    #[test]
    fn no_bank_stands_under_the_bridge() {
        let mesh = exact_mesh(X_LONG, 2000);
        let h = X_LONG[1];
        for (index, (corners, _)) in mesh.triangles.iter().enumerate() {
            let Some(colours) = mesh.corner_colours.get(index) else {
                continue;
            };
            if !colours.contains(&swatch::GRASS.0) {
                continue;
            }
            for p in corners {
                if p[1] / h <= 0.05 {
                    continue;
                }
                let dx = fraction(*p, X_LONG, 0) - 0.42;
                let dz = fraction(*p, X_LONG, 2) - 0.72;
                assert!(
                    dx.hypot(dz) >= 0.05,
                    "grass corner {p:?} above 0.05 H under the bridge"
                );
            }
        }
    }

    /// The sorted plan shares of the distinct corners of `mesh` in its box of `size`,
    /// rounded to 1e-3 (compared within one step). Distinct, because a reflected slab picks the other diagonal,
    /// which changes how often a corner repeats without moving any corner.
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a share of a box times 1000 fits comfortably in an i32"
    )]
    fn plan_shares(mesh: &OpenModelMesh, size: [f32; 3]) -> Vec<(i32, i32)> {
        let mut out = Vec::with_capacity(mesh.triangles.len() * 3);
        for (corners, _) in &mesh.triangles {
            for p in corners {
                let fx = fraction(*p, size, 0);
                let fz = fraction(*p, size, 2);
                out.push(((fx * 1000.0).round() as i32, (fz * 1000.0).round() as i32));
            }
        }
        out.sort_unstable();
        out.dedup();
        out
    }

    #[test]
    fn the_z_long_quadrant_is_the_x_long_one_reflected() {
        let x_mesh = exact_mesh(X_LONG, 2000);
        let z_mesh = exact_mesh(Z_LONG, 2000);
        let mut expected: Vec<(i32, i32)> = plan_shares(&x_mesh, X_LONG)
            .iter()
            .map(|&(fx, fz)| (1000 - fz, 1000 - fx))
            .collect();
        expected.sort_unstable();
        let got = plan_shares(&z_mesh, Z_LONG);
        let diffs: Vec<String> = got
            .iter()
            .zip(expected.iter())
            .enumerate()
            .filter_map(|(i, (g, e))| {
                // A share on a rounding boundary may land one step either side.
                ((g.0 - e.0).abs() > 1 || (g.1 - e.1).abs() > 1)
                    .then_some(format!("{i}: got {g:?} want {e:?}"))
            })
            .take(10)
            .collect();
        assert!(
            got.len() == expected.len() && diffs.is_empty(),
            "z-long corners differ ({} vs {}): {}",
            got.len(),
            expected.len(),
            diffs.join("; ")
        );
    }

    #[test]
    fn the_full_edge_road_runs_along_plus_z_in_both_boxes() {
        // The road along `+z` is centred near share 0.975, so a triangle's centre is the
        // reading that holds in both boxes. In the z-long box the full road along `+z`
        // is the design's `-x` highway, reflected.
        for size in [X_LONG, Z_LONG] {
            let mesh = exact_mesh(size, 2000);
            let h = size[1];
            let mut found = false;
            for (index, (corners, _)) in mesh.triangles.iter().enumerate() {
                let Some(colours) = mesh.corner_colours.get(index) else {
                    continue;
                };
                if !colours.contains(&swatch::ROAD.0) {
                    continue;
                }
                if corners.iter().any(|p| p[1] / h >= 0.02) {
                    continue;
                }
                let span_x = corners
                    .iter()
                    .map(|p| fraction(*p, size, 0))
                    .fold(f32::MIN, f32::max)
                    - corners
                        .iter()
                        .map(|p| fraction(*p, size, 0))
                        .fold(f32::MAX, f32::min);
                let centre_z = corners.iter().map(|p| fraction(*p, size, 2)).sum::<f32>()
                    / corners.len() as f32;
                if span_x >= 0.45 && (1.0 - centre_z).abs() <= 0.05 {
                    found = true;
                }
            }
            assert!(found, "no full edge road along +z in {size:?}");
        }
    }

    #[test]
    fn the_roads_end_square_on_one_line_to_meet_their_neighbours() {
        // The slip road, the branch and the local road all end on the `z` share 0.30
        // line, each with its end edge square to the line and centred where the game
        // shape's open end is, so the pieces beside it connect.
        let size = X_LONG;
        let mesh = exact_mesh(size, 2000);
        let mut ends: Vec<f32> = Vec::new();
        for (index, (corners, _)) in mesh.triangles.iter().enumerate() {
            let Some(colours) = mesh.corner_colours.get(index) else {
                continue;
            };
            if !colours.contains(&swatch::ROAD.0) {
                continue;
            }
            for p in corners {
                if (fraction(*p, size, 2) - 0.30).abs() < 0.004 && p[1] / size[1] < 0.12 {
                    ends.push(fraction(*p, size, 0));
                }
            }
        }
        for centre in [0.207, 0.305, LOCAL_X] {
            let lo = ends.iter().copied().filter(|x| (x - centre).abs() < 0.06);
            let (min, max) = lo.fold((f32::MAX, f32::MIN), |(a, b), x| (a.min(x), b.max(x)));
            assert!(
                max - min > 0.03 && (min.midpoint(max) - centre).abs() < 0.008,
                "the road ending near x share {centre} spans {min}..{max}"
            );
        }
    }
}
