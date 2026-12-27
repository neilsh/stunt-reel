//! The interchange's whole crossing (#2345): the far view of a highway interchange.
//!
//! Two faceted grass hills stand either side of an open gap along `x`, a road runs along `z`
//! over their crests and bridges the gap on two pairs of piers, and four slip roads leave it
//! on their own banks to the box's `x` edges, where they run into the ground road through the
//! gap. A knoll on one hill reaches the top of the box and a lower one stands on the other.
//!
//! With `high_road` the knolls stand under the road and it runs from one summit to the other,
//! high over the gap, with no slip roads: the farthest view, where only that line shows.
//!
//! Every value is chosen by eye from the prop's box shape; nothing is read from the game
//! faces. Plan points are shares `(u, w)` of the box from its `-x` and `-z` edges, heights
//! shares `v` of the box height.

use super::diagonal::{BANK, CROWN, FLANK, INNER, KNOLL, OUTER};
use super::{Frame, mitred_road};
use crate::parts::cable::strut;
use crate::parts::ramp::{Bank, Flanks, Marks, Station, bank, road, road_line, road_marks};
use crate::prelude::*;
use crate::solid::SideShading;

/// The hills' shoulders, the road slab's underside and its surface, height shares.
const SHOULDER: f32 = 0.46;
const SURFACE: f32 = 0.50;
/// How far one piece is seated into its neighbour, a height share: no two solids of a
/// closed mesh may share an edge.
const SEAT: f32 = 0.002;

/// The hill on the `-z` side of the gap: its foot and its shoulder, ring by ring. The
/// shoulder reaches the box's end face with the foot, so the road leaves the box on it.
const NEAR_FOOT: [[f32; 2]; 6] = [
    [0.24, 0.0],
    [0.76, 0.0],
    [0.97, 0.24],
    [0.82, 0.47],
    [0.16, 0.47],
    [0.02, 0.24],
];
const NEAR_SHOULDER: [[f32; 2]; 6] = [
    [0.36, 0.0],
    [0.66, 0.0],
    [0.80, 0.23],
    [0.70, 0.44],
    [0.30, 0.44],
    [0.20, 0.23],
];
/// The hill on the `+z` side.
const FAR_FOOT: [[f32; 2]; 6] = [
    [0.18, 0.53],
    [0.84, 0.53],
    [0.98, 0.72],
    [0.78, 1.0],
    [0.22, 1.0],
    [0.04, 0.76],
];
const FAR_SHOULDER: [[f32; 2]; 6] = [
    [0.30, 0.56],
    [0.70, 0.56],
    [0.80, 0.72],
    [0.68, 1.0],
    [0.34, 1.0],
    [0.21, 0.76],
];
/// Each knoll: its foot's corners, its summit and its height share.
const KNOLLS: [([[f32; 2]; 4], [f32; 2], f32); 2] = [
    (
        [[0.25, 0.22], [0.36, 0.11], [0.44, 0.21], [0.36, 0.33]],
        [0.33, 0.21],
        1.0,
    ),
    (
        [[0.57, 0.73], [0.66, 0.65], [0.75, 0.75], [0.64, 0.86]],
        [0.66, 0.76],
        0.76,
    ),
];

/// The high road's knolls, under the road: as [`KNOLLS`], each summit a slab's thickness
/// under the road's surface.
const PEAKS: [([[f32; 2]; 4], [f32; 2], f32); 2] = [
    (
        [[0.36, 0.25], [0.50, 0.08], [0.64, 0.25], [0.50, 0.40]],
        [0.50, 0.25],
        0.96,
    ),
    (
        [[0.36, 0.75], [0.50, 0.62], [0.64, 0.75], [0.50, 0.88]],
        [0.50, 0.75],
        0.72,
    ),
];
/// The high road's stations `(w, underside)`: up to one summit, over the gap to the other,
/// then down to the far end.
const HIGH: [[f32; 2]; 4] = [[0.0, 0.64], [0.25, 0.96], [0.75, 0.72], [1.0, 0.55]];

/// Half the road's width and half a slip road's, shares of the box width.
const ROAD_HALF: f32 = 0.032;
const SLIP_HALF: f32 = 0.020;
/// The `w` shares where the bridge deck starts and ends, and where its piers stand.
const DECK: [f32; 2] = [0.43, 0.57];
const PIERS: [f32; 2] = [0.470, 0.530];
/// The slip roads' slab, a height share: thin, so their ends lie on the ground.
const SLIP_THICK: f32 = 0.006;
/// The bank's height under a slip road where it leaves the highway and at the box edge.
const SLIP_TOP: f32 = SURFACE - SEAT - SLIP_THICK;
const SLIP_END: f32 = 0.003;
/// One slip road's stations in the `-x`, `-z` quarter, `(u, w, bank top)`, from the highway
/// down to the box edge, where it runs into the ground road through the gap. The other three
/// mirror it. The last segment runs square to that edge, so both corners of the road's end
/// and its bank's lie on it.
const SLIP: [[f32; 3]; 5] = [
    [0.50, 0.33, SLIP_TOP],
    [0.31, 0.415, SLIP_TOP],
    [0.17, 0.452, 0.274],
    [0.07, 0.47, 0.124],
    [0.0, 0.47, SLIP_END],
];

/// The plan position of box shares `(u, w)`.
fn plan(frame: &Frame, u: f32, w: f32) -> [f32; 2] {
    [(u - 0.5) * frame.width, (w - 0.5) * frame.depth]
}

/// The point of box shares `(u, w)` at height share `v`.
fn at(frame: &Frame, u: f32, w: f32, v: f32) -> [f32; 3] {
    let [x, z] = plan(frame, u, w);
    [x, v * frame.height, z]
}

fn station(frame: &Frame, u: f32, w: f32, v: f32) -> Station {
    Station {
        at: plan(frame, u, w),
        top: v * frame.height,
    }
}

/// Adds one hill: a closed loft from foot to shoulder, its face toward the gap darker.
fn hill(model: &mut Model, frame: &Frame, foot: &[[f32; 2]; 6], shoulder: &[[f32; 2]; 6]) {
    let ring = |points: &[[f32; 2]; 6], v: f32| -> Vec<[f32; 3]> {
        points.iter().map(|&[u, w]| at(frame, u, w, v)).collect()
    };
    let rings = [ring(foot, 0.0), ring(shoulder, SHOULDER)];
    let Ok(solid) = Solid::loft(&rings, Caps::Both, SideShading::Faceted) else {
        return;
    };
    // Which side faces the gap: the one whose two foot corners are nearest the box middle.
    let gap = (0..6)
        .min_by(|&a, &b| {
            let from_middle = |i: usize| {
                [i, (i + 1) % 6]
                    .iter()
                    .filter_map(|&k| foot.get(k))
                    .map(|p| (p[1] - 0.5).abs())
                    .sum::<f32>()
            };
            from_middle(a).total_cmp(&from_middle(b))
        })
        .unwrap_or_default();
    // The loft lists two triangles a side in ring order, then the floor's, then the top's.
    let floor = foot.len() - 2;
    for (i, face) in solid.faces.iter().enumerate() {
        let side = i / 2;
        let paint = if side < 6 {
            if side == gap {
                INNER
            } else if side % 2 == 0 {
                OUTER
            } else {
                FLANK
            }
        } else if i < 2 * 6 + floor {
            OUTER
        } else {
            CROWN
        };
        model.add(
            Solid {
                verts: solid.verts.clone(),
                faces: vec![*face],
            },
            paint,
            Look::Flat,
        );
    }
}

/// Both hills and their `knolls`. With `high`, every foot's `u` is remapped from
/// `0.02..0.98` onto `0..1`, so the high road's hills reach the box's `x` sides; the
/// shoulders and summits keep their places.
fn hills(frame: &Frame, knolls: [([[f32; 2]; 4], [f32; 2], f32); 2], high: bool) -> Model {
    let wide6 = |foot: &[[f32; 2]; 6]| -> [[f32; 2]; 6] {
        if high {
            foot.map(|[u, w]| [(u - 0.02) / 0.96, w])
        } else {
            *foot
        }
    };
    let wide4 = |foot: &[[f32; 2]; 4]| -> [[f32; 2]; 4] {
        if high {
            foot.map(|[u, w]| [(u - 0.02) / 0.96, w])
        } else {
            *foot
        }
    };
    let mut model = Model::new();
    hill(&mut model, frame, &wide6(&NEAR_FOOT), &NEAR_SHOULDER);
    hill(&mut model, frame, &wide6(&FAR_FOOT), &FAR_SHOULDER);
    for (foot, [u, w], top) in knolls.map(|(f, s, t)| (wide4(&f), s, t)) {
        let rings = [
            foot.iter()
                .map(|&[u, w]| at(frame, u, w, SHOULDER - SEAT))
                .collect(),
            vec![at(frame, u, w, top); foot.len()],
        ];
        let Ok(solid) = Solid::loft(&rings, Caps::Both, SideShading::Faceted) else {
            continue;
        };
        // Alternate shades, so a knoll reads as a peak from straight above.
        for (i, face) in solid.faces.iter().enumerate() {
            model.add(
                Solid {
                    verts: solid.verts.clone(),
                    faces: vec![*face],
                },
                if (i / 2) % 2 == 0 { KNOLL } else { FLANK },
                Look::Flat,
            );
        }
    }
    model
}

/// The road from end to end and the girder under its span over the gap.
///
/// The road stops 0.2 mm inside each box end, so its end face does not lie in the
/// plane of the hill's end face beneath it (and the two solids share no edge).
fn highway(frame: &Frame) -> Model {
    let h = frame.height;
    let under = SHOULDER - SEAT;
    let end = 0.0002 / frame.depth;
    let mut model = road(
        &[
            station(frame, 0.5, end, under),
            station(frame, 0.5, 1.0 - end, under),
        ],
        ROAD_HALF * frame.width,
        (SURFACE - under) * h,
        swatch::ROAD,
    );
    model.push(road(
        &DECK.map(|w| station(frame, 0.5, w, under - 0.07)),
        (ROAD_HALF - 0.007) * frame.width,
        (0.07 - SEAT) * h,
        swatch::CONCRETE,
    ));
    model
}

/// The high road's underside at `w`, a height share.
fn high_under(w: f32) -> f32 {
    HIGH.windows(2)
        .find_map(|pair| match pair {
            &[[a, low], [b, high]] if w <= b => Some(low + (high - low) * (w - a) / (b - a)),
            _ => None,
        })
        .unwrap_or(SHOULDER)
}

/// One slab of the high road per segment of [`HIGH`], `lift` above its underside.
///
/// The road is straight in plan, so each slab runs a little past its end along its own slope:
/// two that met exactly would share edges.
fn high_slabs(frame: &Frame, lift: f32, half: f32, thick: f32, colour: Colour) -> Model {
    let mut model = Model::new();
    for pair in HIGH.windows(2) {
        let &[[a, low], [b, high]] = pair else {
            continue;
        };
        // Never past the box, and never climbing, so the peak stays the top.
        let past = if b < 1.0 { SEAT } else { 0.0 };
        let fall = (high - low).min(0.0) * past / (b - a);
        model.push(road(
            &[
                station(frame, 0.5, a, low + lift),
                station(frame, 0.5, b + past, high + fall + lift),
            ],
            half,
            thick,
            colour,
        ));
    }
    model
}

/// The high road, its piers and its centre line.
fn high_road(frame: &Frame, budget: &mut Budget, m: &mut Model) {
    let thick = SURFACE - SHOULDER;
    let slabs = high_slabs(
        frame,
        0.0,
        ROAD_HALF * frame.width,
        thick * frame.height,
        swatch::ROAD,
    );
    let roaded = m.try_add(budget, slabs.clone());
    m.try_add(budget, piers(frame, high_under));
    if roaded {
        road_line(
            m,
            budget,
            &slabs,
            &HIGH.map(|[w, under]| station(frame, 0.5, w, under + thick)),
            0.002 * frame.width,
            swatch::WHITE,
        );
    }
}

/// A splayed pair of legs under each end of the span, up to `under` the road there.
///
/// A leaning square strut's lowest foot corner sits `half * run / length` below its
/// foot centre, where `run` is the foot-to-top plan distance and `length` the strut's
/// length; the foot centre is raised by exactly that, solved afresh as raising it
/// shortens the strut, so the lowest corner rests at `y = 0`.
fn piers(frame: &Frame, under: impl Fn(f32) -> f32) -> Model {
    let mut model = Model::new();
    let half = 0.006 * frame.width;
    for w in PIERS {
        for side in [-1.0, 1.0] {
            let top = at(frame, 0.5 + side * 0.018, w, under(w));
            let foot = at(frame, 0.5 + side * 0.040, w, 0.0);
            let run = (top[0] - foot[0]).hypot(top[2] - foot[2]);
            let mut lift = 0.0f32;
            for _ in 0..4 {
                let len = run.hypot(top[1] - lift);
                lift = half * run / len.max(f32::EPSILON);
            }
            model.push(strut([foot[0], lift, foot[2]], top, half, swatch::CONCRETE));
        }
    }
    model
}

/// The four slip roads' stations, each mirrored from [`SLIP`].
fn slip_paths(frame: &Frame) -> [Vec<Station>; 4] {
    [[false, false], [true, false], [false, true], [true, true]].map(|[east, far]| {
        SLIP.iter()
            .map(|&[u, w, v]| {
                station(
                    frame,
                    if east { 1.0 - u } else { u },
                    if far { 1.0 - w } else { w },
                    v,
                )
            })
            .collect()
    })
}

/// The four slip roads, each on its own grass bank.
fn slips(frame: &Frame) -> Model {
    let h = frame.height;
    let spec = Bank {
        half_top: (SLIP_HALF + 0.001) * frame.width,
        run: (0.01 * frame.width / (SHOULDER * h).max(f32::EPSILON)).min(0.5),
        knee: 0.0,
        knee_run: 0.0,
        flanks: Flanks::Both,
        lip: 0.002 * h,
    };
    let mut model = Model::new();
    for path in slip_paths(frame) {
        model.push(bank(&path, spec, BANK));
        // The road stops 0.2 mm short of its bank's end, so the road's end face does
        // not lie in the bank end's plane (and they share no edge); the bank still
        // reaches the box side.
        let mut road_path = path;
        if let (Some(prev), Some(last)) =
            (road_path.iter().rev().nth(1).copied(), road_path.last_mut())
        {
            let d = [last.at[0] - prev.at[0], last.at[1] - prev.at[1]];
            let len = d[0].hypot(d[1]);
            if len > 0.0 {
                last.at = [
                    last.at[0] - d[0] / len * 0.0002,
                    last.at[1] - d[1] / len * 0.0002,
                ];
                last.top -= (last.top - prev.top) / len * 0.0002;
            }
        }
        model.push(mitred_road(
            &road_path,
            SLIP_HALF * frame.width,
            SLIP_THICK * h,
            swatch::ROAD,
        ));
    }
    model
}

/// Low kerbs along both edges of the span.
fn kerbs(frame: &Frame) -> Model {
    let mut model = Model::new();
    for side in [-1.0, 1.0] {
        model.push(road(
            &DECK.map(|w| station(frame, 0.5 + side * (ROAD_HALF - 0.003), w, SURFACE - SEAT)),
            0.004 * frame.width,
            0.07 * frame.height,
            swatch::CONCRETE,
        ));
    }
    model
}

/// The road's surface from end to end.
fn surface(frame: &Frame) -> [Station; 2] {
    [0.0, 1.0].map(|w| station(frame, 0.5, w, SURFACE))
}

/// Lays the road's two edge lines, or nothing when `budget` cannot pay for both.
fn marks(frame: &Frame, budget: &mut Budget, m: &mut Model) {
    let width = frame.width;
    let marks = Marks {
        edge: swatch::WHITE,
        centre: swatch::ROAD_DASH,
        inset: 0.004 * width,
        width: 0.002 * width,
        dash: 0.0,
        gap: 0.05 * width,
    };
    road_marks(
        m,
        budget,
        &highway(frame),
        &surface(frame),
        ROAD_HALF * width,
        marks,
    );
}

/// Draws the crossing into `m`, spending from `budget`: hills, road, piers, the slip roads,
/// kerbs, then the road's marks. The high road takes the place of all but the hills.
pub(super) fn draw(frame: &Frame, high: bool, budget: &mut Budget, m: &mut Model) {
    m.try_add(
        budget,
        hills(frame, if high { PEAKS } else { KNOLLS }, high),
    );
    if high {
        high_road(frame, budget, m);
        return;
    }
    let roaded = m.try_add(budget, highway(frame));
    m.try_add(budget, piers(frame, |_| SHOULDER - 0.06));
    m.try_add(budget, slips(frame));
    m.try_add(budget, kerbs(frame));
    if roaded {
        road_line(
            m,
            budget,
            &highway(frame),
            &surface(frame),
            0.002 * frame.width,
            swatch::WHITE,
        );
        marks(frame, budget, m);
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Interchange, Kind, Params};
    use super::*;
    use crate::testing::{CheckOpts, check_recipe, recipe_case};
    use stunt_core::world::OpenModelMesh;

    /// 0x044B's row.
    const HIGH_ROW: &str = r#"{ kind = "crossing", high_road = true }"#;
    /// The 0x0449 and 0x044A box, and 0x044B's.
    const BOX: [f32; 3] = [128.0, 16.0, 128.0];
    const LOW_BOX: [f32; 3] = [128.0, 12.0, 128.0];

    #[test]
    fn the_crossings_fill_their_boxes_within_their_budgets() {
        let cases = [
            recipe_case("crossing-0449", r#"{ kind = "crossing" }"#),
            recipe_case("crossing-044A", r#"{ kind = "crossing" }"#),
            recipe_case("crossing-044B", HIGH_ROW),
        ];
        check_recipe::<Interchange>(
            &cases,
            &[(90, 0), (59, 0), (10, 0)],
            CheckOpts {
                fit: Interchange::FIT,
                closed_solids: true,
                allow_empty: false,
            },
        );
    }

    /// The mesh at `size` with `budget`, unstretched.
    fn mesh(size: [f32; 3], budget: u32) -> OpenModelMesh {
        // 0x044B alone has the low box.
        let high_road = size[1] < BOX[1];
        let site = Site {
            size,
            seed: 0,
            budget,
        };
        let mut m = Model::new();
        Interchange::build(
            &Params {
                kind: Kind::Crossing,
                high_road,
            },
            &site,
            &mut m,
        );
        m.finish_with(size, FitMode::Exact)
    }

    /// Every corner painted `colour`, in metres.
    fn corners(mesh: &OpenModelMesh, colour: Colour) -> Vec<[f32; 3]> {
        mesh.triangles
            .iter()
            .zip(&mesh.corner_colours)
            .filter(|(_, colours)| colours.contains(&colour.0))
            .flat_map(|((corners, _), _)| corners.iter().copied())
            .collect()
    }

    #[test]
    fn the_road_runs_end_to_end_over_an_open_gap() {
        for (size, budget) in [(BOX, 900), (BOX, 590), (LOW_BOX, 200)] {
            let mesh = mesh(size, budget);
            let road = corners(&mesh, swatch::ROAD);
            for end in [-0.5, 0.5] {
                assert!(
                    road.iter()
                        .any(|p| p[0].abs() < 5.0 && (p[2] - end * size[2]).abs() < 0.1),
                    "the road stops short of z {end} at {budget}"
                );
            }
            // No hill stands in the gap.
            for colour in [OUTER, FLANK, INNER, CROWN, KNOLL] {
                assert!(
                    corners(&mesh, colour)
                        .iter()
                        .all(|p| p[2].abs() > 0.029 * size[2]),
                    "a hill crosses the gap at {budget}"
                );
            }
        }
    }

    #[test]
    fn the_high_road_stays_up_from_one_summit_to_the_other() {
        let road = corners(&mesh(LOW_BOX, 200), swatch::ROAD);
        let [_, height, length] = LOW_BOX;
        // Nowhere between the summits does the road drop below the lower one.
        let between = |p: &&[f32; 3]| p[2].abs() <= 0.25 * length + 0.5;
        assert!(road.iter().filter(between).count() > 0);
        assert!(
            road.iter()
                .filter(between)
                .all(|p| p[1] >= (0.72 - 0.01) * height),
            "the road dips between the peaks"
        );
    }

    #[test]
    fn four_slip_roads_reach_the_sides_unless_the_budget_is_the_floor() {
        for (budget, drawn) in [(900, true), (590, true), (200, false)] {
            let road = corners(&mesh(BOX, budget), swatch::ROAD);
            for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                let reaches = road
                    .iter()
                    .any(|p| (p[0] - x * 64.0).abs() < 0.5 && p[2] * z > 0.0 && p[2].abs() < 12.0);
                assert_eq!(reaches, drawn, "quarter ({x}, {z}) at {budget}");
            }
        }
    }

    #[test]
    fn every_slip_road_end_runs_into_the_ground_road() {
        // The island's road through the gap is two 4 m lanes either side of z = 0.
        const GROUND_HALF: f32 = 4.0;
        for budget in [900, 590] {
            let road = corners(&mesh(BOX, budget), swatch::ROAD);
            for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                let end: Vec<_> = road
                    .iter()
                    .filter(|p| (p[0] - x * BOX[0] / 2.0).abs() < 1e-3 && p[2] * z > 0.0)
                    .collect();
                assert!(!end.is_empty(), "no slip end ({x}, {z}) at {budget}");
                assert!(
                    end.iter().any(|p| p[2] * z < GROUND_HALF - 1.0),
                    "slip end ({x}, {z}) beside the ground road: {end:?}"
                );
                assert!(
                    end.iter().all(|p| p[1] < 0.25),
                    "slip end ({x}, {z}) stands over the ground road: {end:?}"
                );
            }
        }
    }

    #[test]
    fn the_crossing_keeps_within_its_budget_and_tops_out_on_one_knoll() {
        for (size, budget) in [(BOX, 900), (BOX, 590), (LOW_BOX, 200)] {
            let mesh = mesh(size, budget);
            assert!(mesh.triangles.len() <= budget as usize);
            let top = mesh
                .triangles
                .iter()
                .flat_map(|(corners, _)| corners.iter())
                .fold(0.0, |top: f32, p| top.max(p[1]));
            assert!((top - size[1]).abs() < 0.01, "top {top}");
        }
    }
    #[test]
    fn both_corners_of_every_slip_road_end_lie_on_the_box_side() {
        for budget in [900, 590] {
            let mesh = mesh(BOX, budget);
            let half = BOX[0] / 2.0;
            for side in [-1.0f32, 1.0] {
                // Road corners within a road's width of this side are the two slip ends.
                let ends: Vec<f32> = corners(&mesh, swatch::ROAD)
                    .iter()
                    .filter(|p| p[0] * side > half - 1.0)
                    .map(|p| p[0] * side)
                    .collect();
                assert!(!ends.is_empty(), "no slip end at side {side}");
                assert!(
                    ends.iter().all(|x| (x - half).abs() <= 1e-3),
                    "slip end corners {ends:?} miss {half} at {budget}"
                );
            }
        }
    }
}
