//! The interchange recipe: slip quadrants, diagonal hill fragments and a whole crossing.
//!
//! The slip quadrant (#2337) is a slip road climbing a grass bank to a railed bridge over a
//! local road, with flat edge roads on the ground and, on a budget of `LEAN_BELOW` or more,
//! a branch bank peeling away. The
//! diagonal fragments (#2330, in `diagonal`) are two hills joined across a gap. The crossing
//! (#2345, in `crossing`) is the whole interchange seen as one piece.
//!
//! Every value is chosen by eye from the prop's box shape; nothing is read from the game
//! faces. In the slip quadrant, the short side `S` of the box sets every width in metres.
//! A z-long box is the x-long design reflected across its box's anti-diagonal, done by
//! mapping the input points (in the conceptual x-long frame) before any piece is built, so
//! winding stays right and rails and road offsets are built after the mapping.
//!
//! The slip quadrant's piece order for the budget (`try_add` drops later pieces first):
//! banks and the slip and branch roads (the outline), then the bridge parapets (the fullest
//! railing that still leaves room for the flat roads), then the flat roads, then the marks,
//! flat decals that take what is left: `0x0455`/`0x045D`'s budget leaves too little for the
//! edge lines. Between the two plateau stations the slip road has no bank under it: that span
//! is a bridge over the local road. The diagonal
//! kinds' order is `diagonal::draw`'s, and the crossing's `crossing::draw`'s.

use serde::Deserialize;

use crate::parts::railing::{Railing, railing};
use crate::parts::ramp::{Bank, Flanks, Marks, Station, bank, road, road_marks};
use crate::prelude::*;

mod crossing;
mod diagonal;

/// The interchange recipe.
#[derive(Clone, Copy, Debug)]
pub struct Interchange;

/// Which interchange structure a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A slip road climbing its bank to a railed bridge over a local road.
    SlipQuadrant,
    /// Two corner hills joined by a raised road along the anti-diagonal.
    Road,
    /// The road with a lattice parapet along each edge.
    TrussRoad,
    /// The two hills joined only by a thin cable.
    Cable,
    /// Two hills either side of a gap, a road bridging it and four slip roads leaving it.
    Crossing,
}

/// What an interchange row says.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which interchange structure it is.
    pub kind: Kind,
    /// The crossing's road runs high, from one hill's peak to the other's, with no slip roads.
    #[serde(default)]
    pub high_road: bool,
}

/// A design point: box shares `(x, z)` in the conceptual x-long frame and the bank top
/// there as a share of the box height.
type Point = (f32, f32, f32);

/// The slip road's climb: low at the open end `P0`, up to the `P3`/`P4` plateau the
/// bridge spans between, then down `P5` and `P6` to the open end `P7`.
///
/// The open ends line up with the game shape's, placed by eye from its prop sheet (the
/// roads meeting other pieces' roads there): the slip road enters across `x` share
/// 0.805 and leaves on the `z` share 0.296 line, with the branch and the local road.
///
/// Every `z` share here (and in the flat roads below) is the old share remapped by
/// `(old - 0.007047) / 0.990786`, the model's former `z` extents in shares
/// (`0.007047..0.997833`), so the quadrant now fills the short side of its box;
/// the plan widths in `slip_quadrant` are scaled by the same `1 / 0.990786`.
const P0: Point = (0.805, 0.896, 0.03);
const P1: Point = (0.70, 0.896, 0.25);
const P2: Point = (0.59, 0.861, 0.50);
const P3: Point = (0.48, 0.780, 0.75);
const P4: Point = (0.36, 0.659, 0.75);
const P5: Point = (0.28, 0.518, 0.50);
const P6: Point = (0.207, 0.397, 0.25);
const P7: Point = (0.207, 0.296, 0.03);
/// The branch peeling away from `P4` to its own open end on the same line.
const B1: Point = (0.33, 0.498, 0.50);
const B2: Point = (0.305, 0.397, 0.25);
const B3: Point = (0.305, 0.296, 0.03);

/// The slip road's stations, `P0` through `P7`.
const SLIP: [Point; 8] = [P0, P1, P2, P3, P4, P5, P6, P7];
/// The branch's stations, from `P4`.
const BRANCH: [Point; 4] = [P4, B1, B2, B3];

/// The slip road's stations on a budget under [`LEAN_BELOW`]: each climb as one straight run.
const LEAN_SLIP: [Point; 4] = [P0, P3, P4, P7];
/// Below this budget the slip quadrant draws [`LEAN_SLIP`] and leaves out the branch, so that
/// the roads round the box's edge, which hold the design in place, still fit.
const LEAN_BELOW: u32 = 300;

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
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let Some(frame) = Frame::of(site) else {
            return;
        };
        let mut budget = site.budget();
        match p.kind {
            Kind::SlipQuadrant => slip_quadrant(&frame, &mut budget, m),
            Kind::Road | Kind::TrussRoad | Kind::Cable => {
                diagonal::draw(p.kind, &frame, &mut budget, m);
            }
            Kind::Crossing => crossing::draw(&frame, p.high_road, &mut budget, m),
        }
        // Not `ground_swatches`: the cable kind's cable is `ASPHALT`.
        m.ground(GroundKind::Grass, |c| {
            c == swatch::GRASS.0 || diagonal::GREENS.iter().any(|g| c == g.0)
        })
        .ground(GroundKind::Tarmac, |c| c == swatch::ROAD.0);
    }

    fn check(p: &Params) -> Result<(), RecipeError> {
        if p.high_road && p.kind != Kind::Crossing {
            return Err(RecipeError::invalid(
                "high_road is only for a crossing".to_owned(),
            ));
        }
        Ok(())
    }
}

/// A road on `path`, one slab per segment like [`road`], each slab running a little past
/// its end along its own direction so the wedge a bend opens on its outside is covered.
///
/// A slab reaches `half * sin(turn)` past the bend, which lies inside the next slab on
/// the inner side and overhangs its outer edge by a few centimetres. A segment still
/// costs 12 triangles.
fn mitred_road(path: &[Station], half: f32, thick: f32, colour: Colour) -> Model {
    let mut model = Model::new();
    for (i, pair) in path.windows(2).enumerate() {
        let [a, b] = pair else { continue };
        let d = [b.at[0] - a.at[0], b.at[1] - a.at[1]];
        let len = d[0].hypot(d[1]);
        if len <= 0.0 {
            continue;
        }
        let mut end = *b;
        if let Some(c) = path.get(i + 2) {
            let n = [c.at[0] - b.at[0], c.at[1] - b.at[1]];
            let next = n[0].hypot(n[1]);
            if next > 0.0 {
                let cos = ((d[0] * n[0] + d[1] * n[1]) / (len * next)).clamp(-1.0, 1.0);
                let reach = half * cos.acos().sin();
                // The run past the bend falls with the steeper of the two slopes and never
                // climbs, so it stays under the next slab and its marks.
                let slope = ((b.top - a.top) / len).min((c.top - b.top) / next).min(0.0);
                end = Station {
                    at: [b.at[0] + d[0] / len * reach, b.at[1] + d[1] / len * reach],
                    top: b.top + slope * reach,
                };
            }
        }
        model.push(road(&[*a, end], half, thick, colour));
    }
    model
}

/// Builds the slip quadrant into `m`, spending from `budget` in piece order: the banks
/// and the slip and branch roads, then the parapets, then the flat roads, then the marks.
/// Under [`LEAN_BELOW`] the slip road is [`LEAN_SLIP`] and there is no branch.
fn slip_quadrant(frame: &Frame, budget: &mut Budget, m: &mut Model) {
    let s = frame.short;
    let h = frame.height;
    let lean = budget.left() < LEAN_BELOW;
    let slip: &[Point] = if lean { &LEAN_SLIP } else { &SLIP };
    let (up, down) = slip.split_at(slip.len() / 2);
    // The bank: a 0.05 S half top, its foot spreading 0.07 S beyond the top at the
    // plateau height, both flanks sloping with no knee.
    let spec = Bank {
        half_top: 0.05046 * s,
        // A lean bank runs straight past the bend, closer to the local road, so it spreads less.
        run: if lean { 0.06056 } else { 0.07065 } * s / (PLATEAU * h),
        knee: 0.0,
        knee_run: 0.0,
        flanks: Flanks::Both,
        lip: 0.03 * h,
    };
    // 1. The bank up, `P0` to the plateau at `P3`.
    m.try_add(budget, bank(&frame.bank_stations(up), spec, swatch::GRASS));
    // 2. The bank down, from the plateau at `P4` to `P7`. Between `P3` and `P4` there is
    // no bank: the slip road bridges over the local road.
    m.try_add(
        budget,
        bank(&frame.bank_stations(down), spec, swatch::GRASS),
    );
    // 3. The branch bank, peeling away from `P4`: narrower than the slip bank, so its
    // flank stays clear of the local road beside it.
    let narrow = Bank {
        half_top: 0.04542 * s,
        run: 0.05046 * s / (PLATEAU * h),
        ..spec
    };
    if !lean {
        m.try_add(
            budget,
            bank(&frame.bank_stations(&BRANCH), narrow, swatch::GRASS),
        );
    }

    // The slip road's underside sits on the bank tops, so its surface is the bank top
    // plus the lift; the marks take that surface.
    let slip_half = 0.04037 * s;
    let slip_under: Vec<Station> = slip.iter().map(|&p| frame.station(p, p.2)).collect();
    let slip_surface: Vec<Station> = slip
        .iter()
        .map(|&p| frame.station(p, p.2 + ROAD_LIFT))
        .collect();
    // 4. The slip road, `P0` through `P7`.
    let slip_road = mitred_road(&slip_under, slip_half, ROAD_THICK * h, swatch::ROAD);
    let slip_drawn = m.try_add(budget, slip_road.clone());
    // 5. The branch road, from `P4`.
    let branch_under: Vec<Station> = BRANCH.iter().map(|&p| frame.station(p, p.2)).collect();
    if !lean {
        m.try_add(
            budget,
            mitred_road(&branch_under, slip_half, ROAD_THICK * h, swatch::ROAD),
        );
    }
    // 6-8. The flat roads on the ground, each ending square: the highway along `+z`
    // (jogging in from the `+x` edge) into the local road, the highway along `-x`
    // (jogging to the corner), and the local road passing under the bridge span down to
    // the `z` share 0.296 line where the slip road and branch also end. They are built
    // here but added after the parapets, which reserve their cost first.
    let highway_half = 0.02019 * s;
    let flat_thick = FLAT_THICK * h;
    let flat = |points: &[(f32, f32)], half: f32| {
        let path: Vec<Station> = points
            .iter()
            .map(|&(x, z)| frame.flat_station(x, z))
            .collect();
        mitred_road(&path, half, flat_thick, swatch::ROAD)
    };
    // The flat roads' `z` shares are remapped as the slip points are (see `P0`);
    // the extremes are carried past three decimals so their corners land on the
    // box sides within a millimetre instead.
    let flats = [
        flat(
            &[
                (1.0, 0.936_583),
                (0.95, 0.936_583),
                (0.915, 0.976_93),
                (LOCAL_X, 0.976_93),
            ],
            highway_half,
        ),
        flat(
            &[(0.05, 0.936_583), (0.05, 0.093_817), (0.01, 0.013_01)],
            highway_half,
        ),
        flat(&[(LOCAL_X, 0.976_93), (LOCAL_X, 0.295_677)], 0.03028 * s),
    ];
    let flats_cost: u32 = flats.iter().map(Model::tris).sum();

    // 9. Parapets on both edges of the bridge span `P3` to `P4`, standing on the road
    // surface (0.80 H) so their tops reach the box top (1.0 H): the tallest piece, which
    // the exact fit needs to fill the box. The fullest railing that fits is chosen, leaving the flat
    // roads' cost: posts a third of the span apart with two rails, else corner posts
    // with one rail, else corner posts alone. Both edges are budgeted together.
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
        // A spacing a hair over a third of the span, so both edges round to three gaps.
        let full = Railing {
            post_spacing: len * 0.34,
            ..Railing::new(0.20 * h)
        };
        let light = Railing {
            post_spacing: 0.0,
            rails: 1,
            ..Railing::new(0.20 * h)
        };
        let posts = Railing { rails: 0, ..light };
        for spec in [full, light, posts] {
            let model = parapets(spec);
            if model.tris() + flats_cost <= budget.left() {
                m.try_add(budget, model);
                break;
            }
        }
    }
    for flat in flats {
        m.try_add(budget, flat);
    }

    // 10. The slip road's marks, with whatever budget is left: edge lines and centre
    // dashes, white and grey (gold read as planks in film frames).
    let marks = Marks {
        edge: swatch::WHITE,
        centre: swatch::ROAD_DASH,
        inset: 0.00606 * s,
        width: 0.00303 * s,
        dash: 0.05046 * s,
        gap: 0.05046 * s,
    };
    if slip_drawn {
        road_marks(m, budget, &slip_road, &slip_surface, slip_half, marks);
    }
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
            recipe_case("slip-quadrant-045D", SLIP_ROW),
        ];
        check_recipe::<Interchange>(
            &cases,
            &[(44, 0), (35, 0), (44, 0), (35, 0)],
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
            high_road: false,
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
        // The slip road, the branch and the local road all end on the `z` share 0.296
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
                if (fraction(*p, size, 2) - 0.296).abs() < 0.004 && p[1] / size[1] < 0.12 {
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

    /// The plan position `[x, z]` (box-centred metres) of design `point` at `size`.
    fn plan_of(size: [f32; 3], point: Point) -> [f32; 2] {
        let site = site(size, 2000);
        Frame::of(&site).expect("a real box").plan(point.0, point.1)
    }

    /// Whether `colour` paints any corner of triangle `index`.
    fn painted(mesh: &OpenModelMesh, index: usize, colour: Colour) -> bool {
        mesh.corner_colours
            .get(index)
            .is_some_and(|colours| colours.contains(&colour.0))
    }

    /// The mesh of `params` built at `size` with `budget`, unstretched.
    fn built_mesh(params: Params, size: [f32; 3], budget: u32) -> OpenModelMesh {
        let mut m = Model::new();
        Interchange::build(&params, &site(size, budget), &mut m);
        m.finish_with(size, FitMode::Exact)
    }

    #[test]
    fn roads_reach_the_box_sides_their_neighbours_continue_them_at() {
        // Where a neighbouring piece continues a road across a box side, the model
        // reaches that side within a millimetre (shortfall at most 1 mm).
        let slip = Params {
            kind: Kind::SlipQuadrant,
            high_road: false,
        };
        for (size, axis) in [(X_LONG, 2usize), (Z_LONG, 0usize)] {
            let mesh = built_mesh(slip, size, 2000);
            let half = size[axis] / 2.0;
            let pts: Vec<f32> = mesh
                .triangles
                .iter()
                .flat_map(|(corners, _)| corners.iter())
                .map(|p| p[axis])
                .collect();
            let (lo, hi) = (
                pts.iter().copied().fold(f32::MAX, f32::min),
                pts.iter().copied().fold(f32::MIN, f32::max),
            );
            assert!(
                lo <= -half + 0.001 && hi >= half - 0.001,
                "slip quadrant in {size:?}: axis {axis} span {lo}..{hi} against +/-{half}"
            );
        }
        // The crossing's highway meets its neighbours at both `z` ends and its slip
        // roads at both `x` sides, high road or not.
        for high_road in [false, true] {
            let size = if high_road {
                [128.0, 12.0, 128.0]
            } else {
                [128.0, 16.0, 128.0]
            };
            let params = Params {
                kind: Kind::Crossing,
                high_road,
            };
            let mesh = built_mesh(params, size, 2000);
            let road: Vec<[f32; 3]> = mesh
                .triangles
                .iter()
                .zip(&mesh.corner_colours)
                .filter(|(_, colours)| colours.contains(&swatch::ROAD.0))
                .flat_map(|((corners, _), _)| corners.iter().copied())
                .collect();
            for axis in [0usize, 2] {
                let half = size[axis] / 2.0;
                // The high road's slip roads are gone, so only its widened hill feet
                // reach the `x` sides; the road itself meets its neighbours at `z`.
                let pts: Vec<[f32; 3]> = if high_road && axis == 0 {
                    mesh.triangles
                        .iter()
                        .flat_map(|(corners, _)| corners.iter().copied())
                        .collect()
                } else {
                    road.clone()
                };
                let (lo, hi) = (
                    pts.iter().map(|p| p[axis]).fold(f32::MAX, f32::min),
                    pts.iter().map(|p| p[axis]).fold(f32::MIN, f32::max),
                );
                assert!(
                    lo <= -half + 0.001 && hi >= half - 0.001,
                    "crossing high_road={high_road}: axis {axis} span {lo}..{hi} \
                     against +/-{half}"
                );
            }
        }
    }

    #[test]
    fn the_far_budget_keeps_every_road_where_the_near_one_has_it() {
        for size in [X_LONG, Z_LONG] {
            let built = |budget| {
                let mut m = Model::new();
                let params = Params {
                    kind: Kind::SlipQuadrant,
                    high_road: false,
                };
                Interchange::build(&params, &site(size, budget), &mut m);
                m
            };
            let (near, far) = (built(350), built(200));
            assert!(far.tris() <= 200, "{} triangles", far.tris());
            let (near, far) = (near.bounds().expect("near"), far.bounds().expect("far"));
            for (a, b) in [(near.min(), far.min()), (near.max(), far.max())] {
                for axis in 0..3 {
                    let gap = (a[axis] - b[axis]).abs();
                    assert!(gap < 0.01 * size[axis], "{size:?} axis {axis}: {gap} m");
                }
            }
        }
    }

    #[test]
    fn the_bridge_keeps_its_rail_on_both_sides_at_every_row_budget() {
        // The shipped rows' budgets (0x0454 and 0x045C at 44 game tris, 0x0455 and 0x045D at 35),
        // and one with room for the full railing, whose two edges must match.
        let slip_half = 0.04 * 60.0;
        let (wide, tight) = (budget(44, 0), budget(35, 0));
        for (size, budget) in [
            (X_LONG, wide),
            (X_LONG, tight),
            (Z_LONG, wide),
            (Z_LONG, tight),
            (X_LONG, 200),
            (Z_LONG, 200),
            (X_LONG, 2000),
            (Z_LONG, 2000),
        ] {
            let mesh = exact_mesh(size, budget);
            let top = highest(&mesh, swatch::CONCRETE, size[1])
                .unwrap_or_else(|| panic!("no parapet at budget {budget} in {size:?}"));
            assert!(
                top >= 0.97,
                "parapet top {top} H at budget {budget} in {size:?}"
            );
            let (a, b) = (plan_of(size, P3), plan_of(size, P4));
            let d = [b[0] - a[0], b[1] - a[1]];
            let len = d[0].hypot(d[1]);
            let (mut left, mut right) = (0u32, 0u32);
            for (index, (corners, _)) in mesh.triangles.iter().enumerate() {
                if !painted(&mesh, index, swatch::CONCRETE) {
                    continue;
                }
                let centre = corners
                    .iter()
                    .fold([0.0f32; 2], |s, p| [s[0] + p[0] / 3.0, s[1] + p[2] / 3.0]);
                let side = (d[0] * (centre[1] - a[1]) - d[1] * (centre[0] - a[0])) / len;
                if side > 0.5 * slip_half {
                    left += 1;
                } else if side < -0.5 * slip_half {
                    right += 1;
                }
            }
            assert!(
                left > 0 && left == right,
                "bridge edges carry {left} and {right} parapet tris at budget {budget} in {size:?}"
            );
        }
    }

    #[test]
    fn marks_lie_on_the_slip_road_and_every_solid_winds_outward() {
        let slip_half = 0.04 * 60.0;
        for size in [X_LONG, Z_LONG] {
            let mesh = exact_mesh(size, 2000);
            let path: Vec<[f32; 2]> = SLIP.iter().map(|&p| plan_of(size, p)).collect();
            let mut marked = false;
            // The signed volume of each paint's solids: an inward-wound piece shows as a
            // negative or shrunken total for its paint.
            // The marks are flat decals, so they enclose no volume.
            let paints = [swatch::GRASS, swatch::ROAD, swatch::CONCRETE];
            let mut volume = [0.0f32; 3];
            for (index, (corners, _)) in mesh.triangles.iter().enumerate() {
                let [a, b, c] = *corners;
                let v = a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0])
                    + a[2] * (b[0] * c[1] - b[1] * c[0]);
                for (paint, total) in paints.iter().zip(volume.iter_mut()) {
                    if painted(&mesh, index, *paint) {
                        *total += v;
                    }
                }
                if !painted(&mesh, index, swatch::WHITE) {
                    continue;
                }
                marked = true;
                // A mark stands `LIFT` off the road it is laid on.
                let centre = [0, 1, 2].map(|k| (a[k] + b[k] + c[k]) / 3.0);
                let under = surface(&mesh, swatch::ROAD, [centre[0], centre[2]]);
                assert!(
                    under.is_some_and(|y| centre[1] > y && centre[1] - y < 0.01),
                    "mark at {centre:?} does not lie on the road at {under:?}"
                );
                for p in corners {
                    let near = path
                        .windows(2)
                        .filter_map(|w| match w {
                            [a, b] => Some(distance_to_segment([p[0], p[2]], *a, *b)),
                            _ => None,
                        })
                        .fold(f32::MAX, f32::min);
                    assert!(
                        near <= slip_half,
                        "mark corner {p:?} is {near} m off the slip road"
                    );
                }
            }
            assert!(marked, "no marks in {size:?}");
            assert!(
                volume.iter().all(|&v| v > 0.0),
                "a paint's solids wind inward in {size:?}: {volume:?}"
            );
        }
    }

    #[test]
    fn each_row_draws_the_marks_its_budget_leaves_room_for() {
        // 0x0454/0x045C, 0x0455/0x045D and 0x0456/0x045E: the edge lines and the dashes.
        for (size, budget, marks) in [
            (X_LONG, 440, (14, 13)),
            (Z_LONG, 440, (14, 13)),
            (X_LONG, 350, (0, 0)),
            (Z_LONG, 350, (0, 0)),
            (X_LONG, 200, (6, 4)),
            (Z_LONG, 200, (6, 3)),
        ] {
            let params = Params {
                kind: Kind::SlipQuadrant,
                high_road: false,
            };
            let mut m = Model::new();
            Interchange::build(&params, &site(size, budget), &mut m);
            let count = |colour: Colour| {
                m.solids
                    .iter()
                    .filter(|s| s.decal.is_some() && s.rgb == colour.0)
                    .count()
            };
            assert_eq!(
                (count(swatch::WHITE), count(swatch::ROAD_DASH)),
                marks,
                "budget {budget} in {size:?}"
            );
        }
    }

    /// The distance in plan from `p` to the segment `a`-`b`.
    fn distance_to_segment(p: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
        let d = [b[0] - a[0], b[1] - a[1]];
        let len2 = d[0] * d[0] + d[1] * d[1];
        let t = if len2 > 0.0 {
            (((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / len2).clamp(0.0, 1.0)
        } else {
            0.0
        };
        (p[0] - (a[0] + d[0] * t)).hypot(p[1] - (a[1] + d[1] * t))
    }

    /// The height of the highest `colour` surface over plan point `at`, or zero.
    fn surface_height(mesh: &OpenModelMesh, colour: Colour, at: [f32; 2]) -> f32 {
        surface(mesh, colour, at).unwrap_or(0.0)
    }

    /// The height of the highest `colour` surface over plan point `at`, if any covers it.
    fn surface(mesh: &OpenModelMesh, colour: Colour, at: [f32; 2]) -> Option<f32> {
        let mut best: Option<f32> = None;
        for (index, (corners, _)) in mesh.triangles.iter().enumerate() {
            if !painted(mesh, index, colour) {
                continue;
            }
            let [a, b, c] = *corners;
            let det = (b[2] - c[2]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[2] - c[2]);
            if det.abs() < 1e-6 {
                continue;
            }
            let l1 = ((b[2] - c[2]) * (at[0] - c[0]) + (c[0] - b[0]) * (at[1] - c[2])) / det;
            let l2 = ((c[2] - a[2]) * (at[0] - c[0]) + (a[0] - c[0]) * (at[1] - c[2])) / det;
            let l3 = 1.0 - l1 - l2;
            if l1 >= 0.0 && l2 >= 0.0 && l3 >= 0.0 {
                let y = l1 * a[1] + l2 * b[1] + l3 * c[1];
                best = Some(best.map_or(y, |b| b.max(y)));
            }
        }
        best
    }

    #[test]
    fn no_bank_covers_the_local_road() {
        // Along the local road's whole length and across its paving (half width 0.03 S,
        // 1.8 m; sampled to 0.0165 of the 102 m long side, 1.68 m), no grass surface rises
        // above the paving. A bank's toe meets the paving's edge near z share
        // 0.63, a few millimetres above it in the last few centimetres.
        for size in [X_LONG, Z_LONG] {
            let h = size[1];
            for limit in [budget(35, 0), 200] {
                let mesh = exact_mesh(size, limit);
                for step in 31..97u16 {
                    let z = f32::from(step) / 100.0;
                    for off in -5..=5i16 {
                        let across = f32::from(off) * 0.0033;
                        let at = plan_of(size, (LOCAL_X + across, z, 0.0));
                        let height = surface_height(&mesh, swatch::GRASS, at) / h;
                        assert!(
                            height <= FLAT_THICK + 1e-4,
                            "grass {height} H over the local road at z share {z}, x share \
                         {across} off its centre at budget {limit}, in {size:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn the_slip_road_has_no_gap_at_its_bends() {
        // Round each interior station of the slip road and the branch, every point 2 m
        // out (inside the 2.4 m half width) is paved, in both boxes at the tight budget.
        for size in [X_LONG, Z_LONG] {
            let mesh = exact_mesh(size, budget(35, 0));
            for path in [&SLIP[..], &BRANCH[..]] {
                for (i, &point) in path.iter().enumerate().take(path.len() - 1).skip(1) {
                    let centre = plan_of(size, point);
                    for quarter in 0..1440u16 {
                        let angle = (f32::from(quarter) / 4.0).to_radians();
                        let at = [centre[0] + 2.0 * angle.cos(), centre[1] + 2.0 * angle.sin()];
                        assert!(
                            surface(&mesh, swatch::ROAD, at).is_some(),
                            "a gap at station {i} of {point:?}'s road, {} degrees round it, \
                             in {size:?}",
                            f32::from(quarter) / 4.0
                        );
                    }
                }
            }
        }
    }
}
