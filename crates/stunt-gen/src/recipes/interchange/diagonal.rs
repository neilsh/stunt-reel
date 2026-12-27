//! The interchange's diagonal fragment (#2330): two faceted grass hills in the `(-x, +z)` and
//! `(+x, -z)` corners, joined across the gap between them by a raised road, a road with
//! lattice parapets, or one thin cable.
//!
//! Every value is chosen by eye from the prop's box shape; nothing is read from the game
//! faces. The two hills are a half turn of each other, so a hill is laid out once in corner
//! shares `(a, b)`: in from its own `x` edge and in from its own `z` edge. Each hill slopes
//! on every side up to a level shoulder the road starts on; the outer pair of faces, the
//! flank pair and the gap face each have their own green. A knoll near the outer corner
//! reaches the top of the box, and two onramps fork from the road's end, each on its own
//! bank: one running down beside the box's `z` edge and a shorter one beside its `x` edge.
//!
//! The road kinds give the `(+x, -z)` corner an approach instead of its knoll: a concrete
//! block at the height of the bridge deck that meets the box there, with a road on top from
//! the box's `-z` edge down to the raised road's end.

use super::{Frame, Kind, mitred_road};
use crate::parts::cable::{cable, strut};
use crate::parts::post::post;
use crate::parts::ramp::{Bank, Flanks, Marks, Station, bank, road, road_line, road_marks};
use crate::parts::truss::{Pattern, truss};
use crate::prelude::*;
use crate::solid::SideShading;

/// The knolls' darker grass.
pub(super) const KNOLL: Colour = Colour::rgb(46, 92, 44);
/// The hill's outer faces on the box's edges, the inward flanks beside the gap face, the gap
/// face and the top.
pub(super) const OUTER: Colour = Colour::rgb(52, 104, 50);
pub(super) const FLANK: Colour = Colour::rgb(78, 136, 62);
pub(super) const INNER: Colour = swatch::GRASS;
pub(super) const CROWN: Colour = Colour::rgb(92, 146, 66);
/// The parapets' red-oxide steel: a pale or gold lattice reads as a sandy deck from the air.
const STEEL: Colour = swatch::DARK_RED;
/// The onramp banks.
pub(super) const BANK: Colour = Colour::rgb(50, 98, 46);

/// The hills' greens other than `swatch::GRASS`.
pub(super) const GREENS: [Colour; 5] = [KNOLL, OUTER, FLANK, CROWN, BANK];

/// The hills' shoulders, the road's surface and the onramp's surface, height shares.
const SHOULDER: f32 = 0.74;
const SURFACE: f32 = 0.78;
const RAMP_SURFACE: f32 = 0.77;
/// How far one piece is seated into its neighbour, a height share: no two solids of a
/// closed mesh may share an edge.
const SEAT: f32 = 0.002;

/// A hill's foot, its shoulder and its knoll's foot, in corner shares.
const FOOT: [[f32; 2]; 5] = [
    [0.0, 0.0],
    [0.66, 0.0],
    [0.66, 0.20],
    [0.20, 0.66],
    [0.0, 0.66],
];
const SHOULDER_RING: [[f32; 2]; 5] = [
    [0.07, 0.07],
    [0.34, 0.07],
    [0.34, 0.16],
    [0.16, 0.34],
    [0.07, 0.34],
];
const KNOLL_RING: [[f32; 2]; 5] = [
    [0.07, 0.07],
    [0.21, 0.07],
    [0.21, 0.11],
    [0.11, 0.21],
    [0.07, 0.21],
];
/// The knoll's summit.
const SUMMIT: [f32; 2] = [0.11, 0.11];

/// Where the road starts on a shoulder: the same share in from both edges.
const START: f32 = 0.20;
/// The two onramps' stations after the start: corner shares and the bank top there.
/// Each has a slight kink, so the two segments of its bank share no edge.
/// The second stops short of the other hill's first, which runs past its end.
const RAMPS: [[[f32; 3]; 3]; 2] = [
    [
        [0.33, 0.12, SHOULDER],
        [0.62, 0.114, 0.42],
        [0.93, 0.124, 0.03],
    ],
    [
        [0.12, 0.33, SHOULDER],
        [0.114, 0.55, 0.41],
        [0.124, 0.78, 0.03],
    ],
];

/// The approach road's surface, metres: the top of the bridge deck that meets the box.
const LANDING: f32 = 7.77;
/// The approach block's foot and top, far corners in corner shares: battered on its `x` side.
/// Its other inner face is upright, where the road starts down.
const ABUTMENT_FOOT: [f32; 2] = [0.150, 0.139];
const ABUTMENT_TOP: [f32; 2] = [0.125, 0.139];
/// How far the approach stays inside the box's edges, a corner share (13 mm), so it shares no
/// edge with the hill's foot.
const FLUSH: f32 = 0.0002;
/// The approach road's middle, in from the `x` edge: it leaves the block's upright face, drops
/// straight on, and turns to the raised road at [`START`].
const APPROACH: f32 = 0.0625;

/// The road's half width and the parapets' span along the diagonal, shares.
const ROAD_HALF: f32 = 0.06;
const SPAN: [f32; 2] = [0.25, 0.75];
/// Where the two trestles stand along the diagonal: the hills' feet.
const TRESTLES: [f32; 2] = [0.43, 0.57];

/// One hill's place: its corner and the box.
#[derive(Clone, Copy)]
struct Hill<'a> {
    frame: &'a Frame,
    /// `1` for the `(-x, +z)` hill, `-1` for its half turn.
    turn: f32,
}

impl Hill<'_> {
    /// The plan position of corner shares `(a, b)`.
    fn plan(self, a: f32, b: f32) -> [f32; 2] {
        [
            self.turn * (a - 0.5) * self.frame.width,
            self.turn * (0.5 - b) * self.frame.depth,
        ]
    }

    /// The point of corner shares `(a, b)` at height share `v`.
    fn at(self, a: f32, b: f32, v: f32) -> [f32; 3] {
        let [x, z] = self.plan(a, b);
        [x, v * self.frame.height, z]
    }

    fn station(self, a: f32, b: f32, v: f32) -> Station {
        Station {
            at: self.plan(a, b),
            top: v * self.frame.height,
        }
    }

    fn ring(self, ring: &[[f32; 2]], v: f32) -> Vec<[f32; 3]> {
        ring.iter().map(|&[a, b]| self.at(a, b, v)).collect()
    }
}

/// The two hills.
fn both(frame: &Frame) -> [Hill<'_>; 2] {
    [1.0, -1.0].map(|turn| Hill { frame, turn })
}

/// Adds a hill's mound to `model`: the closed loft from foot to shoulder, one paint per face.
fn mound(model: &mut Model, hill: Hill<'_>) {
    let rings = [hill.ring(&FOOT, 0.0), hill.ring(&SHOULDER_RING, SHOULDER)];
    let Ok(solid) = Solid::loft(&rings, Caps::Both, SideShading::Faceted) else {
        return;
    };
    // The loft lists two triangles a side in ring order, then the floor's, then the top's.
    let sides = [OUTER, FLANK, INNER, FLANK, OUTER];
    let floor = FOOT.len() - 2;
    for (i, face) in solid.faces.iter().enumerate() {
        let paint = match sides.get(i / 2) {
            Some(&side) => side,
            None if i < 2 * sides.len() + floor => OUTER,
            None => CROWN,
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

/// Both faceted hills and their knolls; with `approach`, the `(+x, -z)` hill has none.
fn hills(frame: &Frame, approach: bool) -> Model {
    let mut model = Model::new();
    for hill in both(frame) {
        mound(&mut model, hill);
        if approach && hill.turn < 0.0 {
            continue;
        }
        let [a, b] = SUMMIT;
        let knoll = [
            hill.ring(&KNOLL_RING, SHOULDER - SEAT),
            vec![hill.at(a, b, 1.0); KNOLL_RING.len()],
        ];
        if let Ok(solid) = Solid::loft(&knoll, Caps::Both, SideShading::Faceted) {
            model.add(solid, KNOLL, Look::Flat);
        }
    }
    model
}

/// The approach block, its top the level road from the box's edge, and the road from there
/// down to the raised road's end.
fn approach(frame: &Frame) -> Model {
    let [_, hill] = both(frame);
    let h = frame.height;
    let under = SHOULDER - SEAT;
    let thick = (SURFACE - under) * h;
    let landing = LANDING.min(h) - thick;
    let ring = |[a, b]: [f32; 2], y: f32| {
        [[FLUSH, FLUSH], [a, FLUSH], [a, b], [FLUSH, b]]
            .map(|[a, b]| hill.at(a, b, y / h))
            .to_vec()
    };
    let mut model = Model::new();
    let rings = [
        ring(ABUTMENT_FOOT, 0.0),
        ring(ABUTMENT_TOP, landing + thick),
    ];
    if let Ok(solid) = Solid::loft(&rings, Caps::Both, SideShading::Faceted) {
        // The loft lists two triangles a side, then the floor's, then the top's.
        for (i, face) in solid.faces.iter().enumerate() {
            let paint = if i < 10 {
                swatch::CONCRETE
            } else {
                swatch::ROAD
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
    // A centimetre under the raised road, so their tops do not lie in one plane.
    let low = under - 0.01 / h;
    let path = [
        hill.station(APPROACH, ABUTMENT_TOP[1], landing / h),
        hill.station(APPROACH, START, low),
        hill.station(START, START, low),
    ];
    // Not mitred: at the square turn a mitre would run the slope on into the air.
    for pair in path.windows(2) {
        model.push(road(pair, ROAD_HALF * frame.short, thick, swatch::ROAD));
    }
    model
}

/// The road's ends, from one hill's shoulder to the other's, at height share `v`.
fn span_stations(frame: &Frame, v: f32) -> [Station; 2] {
    let [near, far] = both(frame);
    [near.station(START, START, v), far.station(START, START, v)]
}

/// The raised road's surfaced slab.
fn carriageway(frame: &Frame) -> Model {
    let under = SHOULDER - SEAT;
    road(
        &span_stations(frame, under),
        ROAD_HALF * frame.short,
        (SURFACE - under) * frame.height,
        swatch::ROAD,
    )
}

/// The raised road: a concrete girder, the carriageway and its centre strip.
fn deck(frame: &Frame) -> Model {
    let s = frame.short;
    let h = frame.height;
    let under = SHOULDER - SEAT;
    let mut model = road(
        &span_stations(frame, under - 0.06),
        0.042 * s,
        (0.06 - SEAT) * h,
        swatch::CONCRETE,
    );
    let surfaced = carriageway(frame);
    model.push(surfaced.clone());
    road_line(
        &mut model,
        &mut Budget(u32::MAX),
        &surfaced,
        &span_stations(frame, SURFACE),
        0.003 * s,
        swatch::WHITE,
    );
    model
}

/// The onramps: two roads down each hill, each on its own grass bank.
fn onramps(frame: &Frame) -> Model {
    let s = frame.short;
    let h = frame.height;
    let spec = Bank {
        half_top: 0.04 * s,
        run: 0.5,
        knee: 0.0,
        knee_run: 0.0,
        flanks: Flanks::Both,
        lip: 0.02 * h,
    };
    // A flank may not reach outside the box.
    let spec = Bank {
        run: spec.run.min(0.06 * s / (SHOULDER * h).max(f32::EPSILON)),
        ..spec
    };
    let mut model = Model::new();
    for hill in both(frame) {
        for ramp in RAMPS {
            let run: Vec<Station> = ramp
                .iter()
                .map(|&[a, b, v]| hill.station(a, b, v))
                .collect();
            model.push(bank(&run, spec, BANK));
            let mut path = vec![hill.station(START, START, SHOULDER)];
            path.extend(run);
            model.push(mitred_road(
                &path,
                0.03 * s,
                (RAMP_SURFACE - SHOULDER) * h,
                swatch::ROAD,
            ));
        }
    }
    model
}

/// A splayed pair of legs under the road at each hill's foot.
fn trestles(frame: &Frame) -> Model {
    let [hill, _] = both(frame);
    let mut model = Model::new();
    for t in TRESTLES {
        for side in [-1.0, 1.0] {
            model.push(strut(
                hill.at(t + side * 0.07, t - side * 0.07, 0.03),
                hill.at(t + side * 0.028, t - side * 0.028, SHOULDER - 0.04),
                0.006 * frame.short,
                swatch::CONCRETE,
            ));
        }
    }
    model
}

/// The two edges of the road over the span, at height share `v`: `side` is `-1` or `1`.
fn edge(frame: &Frame, side: f32, v: f32) -> [[f32; 3]; 2] {
    let [hill, _] = both(frame);
    let off = side * (ROAD_HALF - 0.005) / core::f32::consts::SQRT_2;
    SPAN.map(|t| hill.at(t + off, t - off, v))
}

/// Low kerbs along both edges of the span. Each kerb is 0.2 mm narrower than the
/// road edge it stood flush with, so its outer face does not lie in the road
/// side's slanted plane.
fn kerbs(frame: &Frame) -> Model {
    let mut model = Model::new();
    for side in [-1.0, 1.0] {
        let [a, b] = edge(frame, side, SURFACE - SEAT).map(|p| Station {
            at: [p[0], p[2]],
            top: p[1],
        });
        model.push(road(
            &[a, b],
            0.005 * frame.short - 0.0002,
            0.04 * frame.height,
            swatch::CONCRETE,
        ));
    }
    model
}

/// A lattice parapet along each edge of the span, reaching the top of the box.
fn lattice(frame: &Frame) -> Model {
    let half = 0.0025 * frame.short;
    let low = SURFACE + half / frame.height;
    let high = 1.0 - half / frame.height;
    let mut model = Model::new();
    for side in [-1.0, 1.0] {
        model.push(truss(
            edge(frame, side, low),
            edge(frame, side, high),
            8,
            Pattern::Cross,
            half,
            STEEL,
        ));
    }
    model
}

/// The anchor posts' tops.
fn anchors(frame: &Frame) -> [[f32; 3]; 2] {
    both(frame).map(|hill| hill.at(START, START, 0.97))
}

/// The two anchor posts and the cable slung between their tops.
fn slung(frame: &Frame, budget: u32) -> Model {
    let s = frame.short;
    let h = frame.height;
    let mut model = Model::new();
    let tops = anchors(frame);
    for top in tops {
        let base = (SHOULDER - SEAT) * h;
        model.push(post(
            [top[0], base, top[2]],
            top[1] - base,
            0.006 * s,
            swatch::CONCRETE,
        ));
    }
    let [a, b] = tops;
    model.push(cable(
        a,
        b,
        0.06 * h,
        0.0025 * s,
        Detail::from_budget(budget),
        swatch::ASPHALT,
    ));
    model
}

/// Lays the raised road's two edge lines, or nothing when `budget` cannot pay for both.
fn marks(frame: &Frame, budget: &mut Budget, m: &mut Model) {
    let s = frame.short;
    let marks = Marks {
        edge: swatch::WHITE,
        centre: swatch::ROAD_DASH,
        inset: 0.006 * s,
        width: 0.003 * s,
        dash: 0.0,
        gap: 0.05 * s,
    };
    road_marks(
        m,
        budget,
        &carriageway(frame),
        &span_stations(frame, SURFACE),
        ROAD_HALF * s,
        marks,
    );
}

/// Draws `kind` into `m`, spending from `budget`: the hills first, then what joins them.
pub(super) fn draw(kind: Kind, frame: &Frame, budget: &mut Budget, m: &mut Model) {
    m.try_add(budget, hills(frame, kind != Kind::Cable));
    match kind {
        Kind::Cable => {
            let detail = budget.left();
            m.try_add(budget, slung(frame, detail));
        }
        Kind::Road | Kind::TrussRoad => {
            m.try_add(budget, approach(frame));
            let decked = m.try_add(budget, deck(frame));
            m.try_add(budget, onramps(frame));
            m.try_add(budget, trestles(frame));
            if kind == Kind::Road {
                m.try_add(budget, kerbs(frame));
            } else {
                m.try_add(budget, lattice(frame));
                if decked {
                    marks(frame, budget, m);
                }
            }
        }
        // The slip quadrant is the parent module's, the crossing `crossing`'s.
        Kind::SlipQuadrant | Kind::Crossing => {}
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Interchange, Params};
    use super::*;
    use crate::testing::{CheckOpts, check_recipe, recipe_case};
    use stunt_core::world::OpenModelMesh;

    /// The 0x044D box.
    const TRUSS_BOX: [f32; 3] = [64.0, 8.5, 64.0];
    /// The 0x044C, 0x044E and 0x044F box.
    const BOX: [f32; 3] = [64.0, 8.0, 64.0];

    #[test]
    fn the_diagonal_kinds_fill_their_boxes_within_their_budgets() {
        let cases = [
            recipe_case("truss-044D", r#"{ kind = "truss_road" }"#),
            recipe_case("road-044E", r#"{ kind = "road" }"#),
            recipe_case("cable-044F", r#"{ kind = "cable" }"#),
            recipe_case("road-044C", r#"{ kind = "road" }"#),
        ];
        check_recipe::<Interchange>(
            &cases,
            &[(312, 1), (42, 0), (8, 0), (292, 0)],
            CheckOpts {
                fit: Interchange::FIT,
                closed_solids: true,
                allow_empty: false,
            },
        );
    }

    /// The mesh of `kind` at `size` with `budget`, unstretched.
    fn mesh(kind: Kind, size: [f32; 3], budget: u32) -> OpenModelMesh {
        let site = Site {
            size,
            seed: 0,
            budget,
        };
        let mut m = Model::new();
        Interchange::build(
            &Params {
                kind,
                high_road: false,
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
    fn the_rows_draw_every_piece_at_their_budgets() {
        // 044D (312 game tris, near 1), 044E (42, far only), 044F (8, far only) and 044C
        // (292, far only).
        for (kind, size, tris, near, full) in [
            (Kind::TrussRoad, TRUSS_BOX, 312, 1, 1042),
            (Kind::Road, BOX, 42, 0, 414),
            (Kind::Cable, BOX, 8, 0, 120),
            (Kind::Road, BOX, 292, 0, 414),
        ] {
            let built = mesh(kind, size, budget(tris, near));
            assert_eq!(built.triangles.len(), full, "{kind:?}");
        }
    }

    #[test]
    fn every_road_end_forks_two_onramps_at_the_shipped_budgets() {
        // 044C, 044D and 044E.
        for (kind, size, tris, near) in [
            (Kind::Road, BOX, 292, 0),
            (Kind::TrussRoad, TRUSS_BOX, 312, 1),
            (Kind::Road, BOX, 42, 0),
        ] {
            let mesh = mesh(kind, size, budget(tris, near));
            let frame = Frame::of(&Site {
                size,
                seed: 0,
                budget: 0,
            })
            .expect("a real box");
            for (colour, what) in [(swatch::ROAD, "road"), (BANK, "bank")] {
                let points = corners(&mesh, colour);
                for hill in both(&frame) {
                    for [.., [a, b, _]] in RAMPS {
                        let end = hill.plan(a, b);
                        assert!(
                            points
                                .iter()
                                .any(|p| (p[0] - end[0]).hypot(p[2] - end[1]) < 0.06 * frame.short),
                            "no {what} reaches {end:?} on {kind:?} at {tris} game tris"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn the_hills_stand_in_two_opposite_corners_and_leave_the_others_open() {
        for kind in [Kind::TrussRoad, Kind::Road, Kind::Cable] {
            let grass = corners(&mesh(kind, BOX, 2000), KNOLL);
            assert!(!grass.is_empty());
            // Each knoll is on the line x = -z, in its own corner.
            assert!(
                grass
                    .iter()
                    .all(|p| p[0] * p[2] <= 0.0 || p[0].abs() > 30.0)
            );
            assert!(grass.iter().any(|p| p[0] < -20.0 && p[2] > 20.0));
            // The approach takes the other knoll's place on the road kinds.
            let second = grass.iter().any(|p| p[0] > 20.0 && p[2] < -20.0);
            assert_eq!(second, kind == Kind::Cable, "{kind:?}");
            assert!(!grass.iter().any(|p| p[0] > 20.0 && p[2] > 20.0));
        }
    }

    #[test]
    fn the_road_runs_the_anti_diagonal_and_its_ends_rest_on_the_shoulders() {
        let mesh = mesh(Kind::Road, BOX, 2000);
        let surface = SURFACE * BOX[1];
        let centre: Vec<[f32; 3]> = corners(&mesh, swatch::WHITE);
        assert!(!centre.is_empty());
        assert!(
            centre.iter().all(|p| (p[0] + p[2]).abs() < 1.0),
            "the centre strip leaves x = -z"
        );
        let reach = centre.iter().map(|p| p[0]).fold(f32::MIN, f32::max);
        let [end, _] = anchors(
            &Frame::of(&Site {
                size: BOX,
                seed: 0,
                budget: 0,
            })
            .expect("a real box"),
        );
        assert!(
            (reach + end[0]).abs() < 0.5,
            "the road ends at x {reach}, not over a shoulder"
        );
        // Clear of the approach's corner, which climbs higher.
        let road: Vec<[f32; 3]> = corners(&mesh, swatch::ROAD)
            .into_iter()
            .filter(|p| p[0] < 18.0 || p[2] > -18.0)
            .collect();
        let top = road.iter().map(|p| p[1]).fold(f32::MIN, f32::max);
        assert!((top - surface).abs() < 0.01, "road surface at {top}");
        assert!(surface > SHOULDER * BOX[1]);
    }

    #[test]
    fn the_approach_road_meets_the_box_edge_where_the_deck_arrives() {
        for (kind, size) in [(Kind::TrussRoad, TRUSS_BOX), (Kind::Road, BOX)] {
            let mesh = mesh(kind, size, 2000);
            let edge: Vec<[f32; 3]> = corners(&mesh, swatch::ROAD)
                .into_iter()
                .filter(|p| p[0] > 20.0 && p[2] < -31.9 && (p[1] - LANDING).abs() < 0.01)
                .collect();
            // The 7.8 m deck spans x 24.1 to 31.9 here.
            let reach = |from: f32| edge.iter().any(|p| (p[0] - from).abs() < 0.2);
            assert!(reach(24.1) && reach(31.9), "{kind:?}: {edge:?}");
            let block = corners(&mesh, swatch::CONCRETE);
            assert!(
                block
                    .iter()
                    .any(|p| p[0] > 31.9 && p[2] < -31.9 && p[1] < 0.1),
                "{kind:?}: the block does not stand on the ground"
            );
        }
    }

    #[test]
    fn the_approach_road_stays_on_top_of_its_block() {
        for (kind, size) in [(Kind::TrussRoad, TRUSS_BOX), (Kind::Road, BOX)] {
            let mesh = mesh(kind, size, 2000);
            let road: Vec<[[f32; 3]; 3]> = mesh
                .triangles
                .iter()
                .zip(&mesh.corner_colours)
                .filter(|(_, colours)| colours.contains(&swatch::ROAD.0))
                .map(|((corners, _), _)| *corners)
                .collect();
            // The highest road over `(x, z)`.
            let surface = |x: f32, z: f32| {
                road.iter()
                    .filter_map(|&[a, b, c]| {
                        let cross = |p: [f32; 3], q: [f32; 3]| {
                            (q[0] - p[0]) * (z - p[2]) - (q[2] - p[2]) * (x - p[0])
                        };
                        let w = [cross(b, c), cross(c, a), cross(a, b)];
                        let sum: f32 = w.iter().sum();
                        let inside = w.iter().all(|v| v * sum >= 0.0) && sum.abs() > 1e-3;
                        inside.then(|| (w[0] * a[1] + w[1] * b[1] + w[2] * c[1]) / sum)
                    })
                    .fold(f32::MIN, f32::max)
            };
            // The block's top under the road, x 24.3 to 31.7 and z -31.9 to -23.2.
            for i in 0..=8u8 {
                for j in 0..=12u8 {
                    let x = 24.3 + 7.4 * f32::from(i) / 8.0;
                    let z = -31.9 + 8.7 * f32::from(j) / 12.0;
                    let y = surface(x, z);
                    assert!(y > LANDING - 0.02, "{kind:?}: road at {y} over ({x}, {z})");
                }
            }
        }
    }

    #[test]
    fn the_lattice_stands_on_both_edges_of_the_road() {
        let mesh = mesh(Kind::TrussRoad, TRUSS_BOX, 2000);
        let members = corners(&mesh, STEEL);
        let top = members.iter().map(|p| p[1]).fold(f32::MIN, f32::max);
        assert!(top > 0.99 * TRUSS_BOX[1], "lattice top {top}");
        // Either side of x = -z.
        let left = members.iter().filter(|p| p[0] + p[2] > 3.0).count();
        let right = members.iter().filter(|p| p[0] + p[2] < -3.0).count();
        assert!(left > 0 && left == right, "{left} and {right}");
    }

    #[test]
    fn the_cable_ends_on_the_two_anchor_posts() {
        let mesh = mesh(Kind::Cable, BOX, budget(8, 0));
        let posts = corners(&mesh, swatch::CONCRETE);
        let cable = corners(&mesh, swatch::ASPHALT);
        let half = 0.0025 * BOX[2];
        let frame = Frame::of(&Site {
            size: BOX,
            seed: 0,
            budget: 0,
        })
        .expect("a real box");
        for end in anchors(&frame) {
            let near = |points: &[[f32; 3]], reach: f32| {
                points.iter().any(|p| {
                    (p[0] - end[0]).hypot(p[2] - end[2]) <= reach && (p[1] - end[1]).abs() <= reach
                })
            };
            assert!(near(&posts, 0.006 * BOX[2] * 1.5), "no post top at {end:?}");
            assert!(near(&cable, half * 1.5), "the cable misses {end:?}");
        }
        assert!(!mesh.triangles.is_empty());
    }
}
