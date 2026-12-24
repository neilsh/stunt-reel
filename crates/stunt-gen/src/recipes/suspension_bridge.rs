//! The red suspension bridge (#3027): its towers, deck spans and sloping main cable spans, our own
//! design informed by the real Golden Gate Bridge.
//!
//! Every kind builds in [`FitMode::Exact`] metres, `z` along the bridge, from a design size the
//! box is measured against: a box of another size scales the model to stay inside it. A cable
//! span hangs from its box's top, so spans whose boxes start at different heights still meet.
//! The main spans lie on one parabola, so their ends join each other and the tower's saddle;
//! the side span follows its own sagged curve up to the same height at the tower.
//!
//! The bridge fills the view from kilometres off, so every triangle is one an eye can meet: a face
//! buried in another part or pressed against the next model is left out, and the shapes are facets
//! that shade apart rather than steps, whose faces all shade alike.

use serde::Deserialize;

use crate::prelude::*;
use crate::solid::{SideShading, facing};

/// The suspension bridge recipe.
#[derive(Clone, Copy, Debug)]
pub struct SuspensionBridge;

/// Which distance level a row stands for.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Distance {
    /// The full model.
    Near,
    /// The model drawn at a middle distance, with thicker cables.
    Mid,
    /// The simplified model drawn far away.
    Far,
}

/// Which of the four cable spans a cable row is.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Span {
    /// The long span from a tower down to the deck outside the main span.
    Side,
    /// The main span's part next to a tower.
    Upper,
    /// The main span's part between [`Self::Upper`] and [`Self::Lower`].
    Middle,
    /// The main span's part that reaches mid-span.
    Lower,
}

/// What a suspension bridge row says.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Params {
    /// A tower with its pier and its own piece of deck.
    Tower {
        /// The distance level.
        distance: Distance,
    },
    /// A deck span, as long as its box.
    Deck {
        /// The distance level.
        distance: Distance,
    },
    /// A main cable span with its hangers, rising toward `+z`.
    Cable {
        /// Which span.
        span: Span,
        /// The distance level.
        distance: Distance,
    },
}

/// International Orange, the bridge's own paint: no swatch is this vermilion.
const ORANGE: Colour = Colour::rgb(192, 54, 44);
/// The paint in recesses and on the folds' shaded sides.
const SHADE: Colour = Colour::rgb(144, 40, 33);
/// The road.
const ROAD: Colour = swatch::ASPHALT;
/// The walkways, the real ones' warm pale concrete: every grey role draws blue on the island.
const WALK: Colour = Colour::rgb(204, 172, 168);
/// The piers' concrete, the walkways' in a paler shade.
const PIER: Colour = Colour::rgb(222, 185, 156);

/// The deck lamps' palette index, amber.
const DECK_LAMP: u8 = 217;
/// The tower tops' palette index, red.
const BEACON_LAMP: u8 = 215;

/// The tower's design width, height and length.
const TOWER: [f32; 3] = [20.0, 83.0, 8.0];
/// The deck's design width and height; its length is its box's.
const DECK: [f32; 2] = [13.8, 3.7];
/// The world height of the deck box's floor.
const DECK_FLOOR: f32 = 18.5;
/// A cable box's design width.
const CABLE_WIDTH: f32 = 3.0;

/// The cables' distance either side of the bridge's middle, and the tower legs'.
const CABLE_X: f32 = 6.5;
/// The cable's height at the tower's two faces.
const CABLE_AT_TOWER: f32 = 78.1;
/// The cable's height over the middle of a saddle, inside the housing.
const CABLE_OVER_SADDLE: f32 = 80.2;
/// The cable's height at mid-span.
const CABLE_AT_MID: f32 = 22.3;
/// Half the main span.
const HALF_MAIN: f32 = 192.0;
/// The side span cable's height at its low end.
const SIDE_LOW: f32 = 22.4;
/// The side span cable's sag below its chord.
const SIDE_SAG: f32 = 3.0;

/// The cable's radius and a hanger's width.
const fn rods(distance: Distance) -> (f32, f32) {
    match distance {
        Distance::Near => (0.45, 0.14),
        Distance::Mid => (0.5, 0.18),
        Distance::Far => (0.6, 0.35),
    }
}

/// The cable's straight pieces in every span: over the main spans a 21⅓ m chord strays about
/// 0.2 m from the parabola, and over the side span a 61⅓ m chord strays about 0.3 m from its own
/// curve, both inside the cable's smallest radius (0.45 m).
const SEGMENTS: u8 = 3;

/// The cable's sides.
const fn cable_sides(distance: Distance) -> u8 {
    match distance {
        Distance::Near | Distance::Mid => 6,
        Distance::Far => 4,
    }
}

/// A span's shape and pieces.
#[derive(Clone, Copy, Debug)]
struct SpanDesign {
    /// The span's length along `z`.
    length: f32,
    /// The world height of its box's top.
    top: f32,
    /// The least height of the rows' boxes.
    height: f32,
    /// Equal parts of the span the hangers stand between.
    bays: u8,
    /// Hangers from the low end, one at the end of each of the first parts.
    hangers: u8,
}

impl Span {
    const fn design(self) -> SpanDesign {
        let main = SpanDesign {
            length: 64.0,
            top: 78.6,
            height: 58.6,
            bays: 8,
            hangers: 8,
        };
        match self {
            Self::Side => SpanDesign {
                length: 184.0,
                top: 79.0,
                height: 59.0,
                bays: 16,
                hangers: 15,
            },
            // No hanger at the tower's own face.
            Self::Upper => SpanDesign { hangers: 7, ..main },
            Self::Middle => SpanDesign {
                top: 50.6,
                height: 30.6,
                ..main
            },
            Self::Lower => SpanDesign {
                top: 32.5,
                height: 12.5,
                ..main
            },
        }
    }

    /// The cable's world height at share `t` of the span from its low end.
    fn height_at(self, t: f32) -> f32 {
        let main = |from: f32| {
            let d = (from + self.design().length * t) / HALF_MAIN;
            CABLE_AT_MID + (CABLE_AT_TOWER - CABLE_AT_MID) * d * d
        };
        match self {
            Self::Side => {
                SIDE_LOW + (CABLE_AT_TOWER - SIDE_LOW) * t - 4.0 * SIDE_SAG * t * (1.0 - t)
            }
            Self::Upper => main(128.0),
            Self::Middle => main(64.0),
            Self::Lower => main(0.0),
        }
    }
}

impl Recipe for SuspensionBridge {
    const NAME: &'static str = "suspension_bridge";
    const FLOOR: u32 = 200;
    const FIT: FitMode = FitMode::Exact;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let [width, height, length] = site.size;
        let mut out = Parts {
            model: Model::new(),
            budget: site.budget(),
        };
        let model = match *p {
            Params::Tower { distance } => {
                if distance == Distance::Far {
                    far_tower(&mut out);
                } else {
                    tower(&mut out, rods(distance).0);
                }
                out.model
                    .scale([width / TOWER[0], height / TOWER[1], length / TOWER[2]])
            }
            Params::Deck { distance } => {
                deck(&mut out, distance, length);
                out.model.translate([0.0, -DECK_FLOOR, 0.0]).scale([
                    width / DECK[0],
                    height / DECK[1],
                    1.0,
                ])
            }
            Params::Cable { span, distance } => {
                let design = span.design();
                // The hangers start at the box's floor, just under the walkway.
                cable_span(
                    &mut out,
                    span,
                    distance,
                    design.top - height.max(design.height),
                );
                out.model
                    .translate([0.0, -design.top, 0.0])
                    .scale([
                        (width / CABLE_WIDTH).min(1.0),
                        (height / design.height).min(1.0),
                        length / design.length,
                    ])
                    .translate([0.0, height, 0.0])
            }
        };
        m.push(model);
        // The road is the one part this recipe paints in its grey.
        m.ground(GroundKind::Tarmac, |c| c == ROAD.0);
    }
}

/// A model being built within a budget.
struct Parts {
    model: Model,
    budget: Budget,
}

impl Parts {
    /// Adds a solid when the budget can pay for it.
    fn add_as(&mut self, solid: Solid, colour: Colour, look: Look) {
        self.model
            .try_add_solid(&mut self.budget, solid, colour, look);
    }

    /// Adds a flat-shaded solid when the budget can pay for it.
    fn add(&mut self, solid: Solid, colour: Colour) {
        self.add_as(solid, colour, Look::Flat);
    }

    /// Adds the one-sided convex polygon `ring` seen from `out`.
    fn face(&mut self, ring: &[[f32; 3]], out: [f32; 3], colour: Colour) {
        self.add(facing(ring, out), colour);
    }

    /// Adds the walls joining `rings` in order, open at both ends.
    fn walls(&mut self, rings: &[Vec<[f32; 3]>], colour: Colour) {
        if let Ok(solid) = Solid::loft(rings, Caps::Neither, SideShading::Faceted) {
            self.add(solid, colour);
        }
    }

    /// Adds the strip whose edge in the `x`-`y` plane runs from `a` to `b`, along `z`, seen from
    /// `out`.
    fn along(&mut self, [a, b]: [[f32; 2]; 2], z: [f32; 2], out: [f32; 2], colour: Colour) {
        self.face(
            &[
                [a[0], a[1], z[0]],
                [b[0], b[1], z[0]],
                [b[0], b[1], z[1]],
                [a[0], a[1], z[1]],
            ],
            [out[0], out[1], 0.0],
            colour,
        );
    }

    /// Adds the strip whose edge in the `z`-`y` plane runs from `a` to `b`, across the bridge
    /// between the legs' middles, seen from `out`.
    fn across(&mut self, [a, b]: [[f32; 2]; 2], out: [f32; 2], colour: Colour) {
        let x = CABLE_X;
        self.face(
            &[
                [-x, a[1], a[0]],
                [x, a[1], a[0]],
                [x, b[1], b[0]],
                [-x, b[1], b[0]],
            ],
            [0.0, out[1], out[0]],
            colour,
        );
    }

    /// Adds a beam across the bridge between the legs, `half` deep either side of its middle.
    fn cross_beam(&mut self, y: [f32; 2], half: f32) {
        self.across([[-half, y[1]], [half, y[1]]], [0.0, 1.0], ORANGE);
        self.across([[-half, y[0]], [half, y[0]]], [0.0, -1.0], ORANGE);
        for face in [-1.0, 1.0] {
            let z = face * half;
            self.across([[z, y[0]], [z, y[1]]], [face, 0.0], ORANGE);
        }
    }

    /// Adds one cross of braces between the legs over heights `y`, each member as deep as both
    /// planes of the real bracing.
    fn cross_brace(&mut self, y: [f32; 2], thick: f32) {
        for [a, b] in [y, [y[1], y[0]]] {
            let ring = |x: f32, at: f32| {
                vec![
                    [x, at - thick, -2.0],
                    [x, at + thick, -2.0],
                    [x, at + thick, 2.0],
                    [x, at - thick, 2.0],
                ]
            };
            self.walls(&[ring(-5.0, a), ring(5.0, b)], ORANGE);
        }
    }
}

/// The level rectangle of half width `hx` and half depth `hz` about `x` at height `y`.
fn rect(x: f32, y: f32, hx: f32, hz: f32) -> Vec<[f32; 3]> {
    vec![
        [x - hx, y, -hz],
        [x + hx, y, -hz],
        [x + hx, y, hz],
        [x - hx, y, hz],
    ]
}

/// The level rectangle of half width `hx` and half depth `hz` about `x` with its corners cut
/// back by `cut` in width and depth, at height `y`.
fn chamfered(x: f32, y: f32, hx: f32, hz: f32, [cx, cz]: [f32; 2]) -> Vec<[f32; 3]> {
    [
        [-hx + cx, -hz],
        [hx - cx, -hz],
        [hx, -hz + cz],
        [hx, hz - cz],
        [hx - cx, hz],
        [-hx + cx, hz],
        [-hx, hz - cz],
        [-hx, -hz + cz],
    ]
    .iter()
    .map(|&[u, w]| [x + u, y, w])
    .collect()
}

/// A round section of `sides` in the upright plane at `z`, about `(x, y)`, its corner on top,
/// flattened where it would pass `ceiling`.
fn cable_ring(x: f32, y: f32, z: f32, radius: f32, sides: u8, ceiling: f32) -> Vec<[f32; 3]> {
    (0..sides)
        .map(|k| {
            let a = std::f32::consts::TAU * (0.25 + f32::from(k) / f32::from(sides));
            let (sin, cos) = a.sin_cos();
            [x + radius * cos, (y + radius * sin).min(ceiling), z]
        })
        .collect()
}

/// Adds the cable through `rings`, shaded round.
fn cable(out: &mut Parts, rings: &[Vec<[f32; 3]>], caps: Caps) {
    if let Ok(solid) = Solid::loft(rings, caps, SideShading::Smooth) {
        out.add_as(solid, ORANGE, Look::Smooth);
    }
}

/// The cable's height at `z` along `span`'s straight pieces.
fn cable_height(span: Span, z: f32) -> f32 {
    let n = f32::from(SEGMENTS);
    let s = ((z / span.design().length + 0.5) * n).clamp(0.0, n);
    let k = s.floor().min(n - 1.0);
    let (a, b) = (span.height_at(k / n), span.height_at((k + 1.0) / n));
    a + (b - a) * (s - k)
}

/// A main cable span: the cable as one bent rod, then its three-sided hangers from the height
/// `floor` up into it.
fn cable_span(out: &mut Parts, span: Span, distance: Distance, floor: f32) {
    let design = span.design();
    let (radius, width) = rods(distance);
    let half = design.length / 2.0;
    let sides = cable_sides(distance);
    let rings: Vec<_> = (0..=SEGMENTS)
        .map(|k| {
            let t = f32::from(k) / f32::from(SEGMENTS);
            let z = design.length * t - half;
            cable_ring(0.0, span.height_at(t), z, radius, sides, design.top)
        })
        .collect();
    // Every end meets the next span or the tower but the side span's low one.
    let caps = if span == Span::Side {
        Caps::Start
    } else {
        Caps::Neither
    };
    cable(out, &rings, caps);
    if span == Span::Lower {
        centre_tie_housing(out, radius, half);
    }
    let step = if distance == Distance::Far { 2 } else { 1 };
    // The triangle's corners sit this far from its middle.
    let reach = width / 3.0f32.sqrt();
    for i in (step..=design.hangers).step_by(usize::from(step)) {
        let t = f32::from(i) / f32::from(design.bays);
        let z = (design.length * t - half).min(half - 1.5 * reach);
        let top = cable_height(span, z);
        let foot = |y: f32| {
            (0..3u8)
                .map(|k| {
                    let a = std::f32::consts::TAU * (0.25 + f32::from(k) / 3.0);
                    [reach * a.cos(), y, z + reach * a.sin()]
                })
                .collect::<Vec<_>>()
        };
        out.walls(&[foot(floor), foot(top)], ORANGE);
    }
}

/// The centre-tie housing a [`Span::Lower`] span's cable runs into at its low end: a concrete-tan
/// block standing on the kerb's level, its top a darker cap chamfered in above the cable, centred
/// on the cable and clear of the row box's ends once placed at either yaw.
fn centre_tie_housing(out: &mut Parts, radius: f32, half: f32) {
    let base = KERB[2];
    let top = Span::Lower.height_at(0.0) + radius + 0.38;
    let shoulder = top - 0.42;
    let (hx, hz) = (0.8, 1.7);
    let zc = -half + hz;
    let ring = |y: f32, hx: f32, hz: f32, cut: [f32; 2]| {
        chamfered(0.0, y, hx, hz, cut)
            .iter()
            .map(|&[x, y, z]| [x, y, z + zc])
            .collect::<Vec<_>>()
    };
    let body = ring(base, hx, hz, [0.25, 0.5]);
    let shoulder_ring = ring(shoulder, hx, hz, [0.25, 0.5]);
    let cap = ring(top, 0.54, 1.28, [0.18, 0.4]);
    out.walls(&[body.clone(), shoulder_ring.clone()], PIER);
    out.walls(&[shoulder_ring, cap.clone()], PIER.darker(0.35));
    out.face(&cap, [0.0, 1.0, 0.0], PIER.darker(0.35));
    // The housing overhangs the kerb both sides, so its underside shows from below.
    out.face(&body, [0.0, -1.0, 0.0], PIER);
}

/// The road's surface.
const ROAD_TOP: f32 = 20.98;
/// The deck's kerb: its inner and outer edge, and its top.
const KERB: [f32; 3] = [6.35, 6.9, 21.2];
/// The truss's web, just outside the hangers' feet.
const WEB: f32 = 6.62;

/// The road, walkways and underside every deck piece shares over `z`.
fn roadway(out: &mut Parts, z: [f32; 2]) {
    let up = [0.0, 1.0];
    out.along([[-4.05, ROAD_TOP], [4.05, ROAD_TOP]], z, up, ROAD);
    for side in [-1.0, 1.0] {
        let walk = [side * 4.05, side * KERB[0]].map(|x| [x, ROAD_TOP]);
        out.along(walk, z, up, WALK);
    }
    let under = [-KERB[1], KERB[1]].map(|x| [x, DECK_FLOOR]);
    out.along(under, z, [0.0, -1.0], SHADE);
}

/// The kerb the hangers stand in, on one side over `z`.
fn kerb(out: &mut Parts, side: f32, z: [f32; 2]) {
    let [inner, outer, top] = KERB;
    let [inner, outer] = [side * inner, side * outer];
    out.along([[inner, ROAD_TOP], [inner, top]], z, [-side, 0.0], ORANGE);
    out.along([[inner, top], [outer, top]], z, [0.0, 1.0], ORANGE);
}

/// The hand rail through `path`, each point an `x` and a `z`.
fn rail(out: &mut Parts, path: &[[f32; 2]]) {
    let rings: Vec<_> = path
        .iter()
        .map(|&[x, z]| vec![[x - 0.09, 22.2, z], [x + 0.09, 22.2, z], [x, 22.02, z]])
        .collect();
    out.walls(&rings, ORANGE);
}

/// One side of the deck's stiffening truss over `z`: the top chord with the kerb, a dark web set
/// well back, so that the two part at a distance, the row of braces before it, one triangle each,
/// and the bottom chord.
fn truss(out: &mut Parts, side: f32, z: [f32; 2]) {
    let ([_, outer, top], web) = (KERB, WEB);
    let at = |x: f32, y: f32| [side * x, y];
    for (edge, normal, colour) in [
        ([at(outer, top), at(outer, 20.72)], [side, 0.0], ORANGE),
        ([at(outer, 20.72), at(web, 20.72)], [0.0, -1.0], ORANGE),
        (
            [at(web, 20.72), at(web, 18.9)],
            [side, 0.0],
            ORANGE.darker(0.5),
        ),
        ([at(web, 18.95), at(outer, 18.9)], [0.0, 1.0], ORANGE),
        (
            [at(outer, 18.9), at(outer, DECK_FLOOR)],
            [side, 0.0],
            ORANGE,
        ),
    ] {
        out.along(edge, z, normal, colour);
    }
    let length = z[1] - z[0];
    let bays = (length / 6.0).round().max(1.0);
    let bay = length / bays;
    let mut braces = Solid::default();
    for k in (0u16..).map(f32::from).take_while(|&k| k < bays) {
        let from = z[0] + bay * k;
        braces.append(facing(
            &[
                [side * 6.88, 18.7, from + 0.16 * bay],
                [side * 6.88, 18.7, from + 0.84 * bay],
                [side * 6.88, 20.9, from + 0.5 * bay],
            ],
            [side, 0.0, 0.0],
        ));
    }
    out.add(braces, ORANGE);
}

/// A deck span `length` long: road, walkways, kerbs, hand rails and trusses, with lamps.
fn deck(out: &mut Parts, distance: Distance, length: f32) {
    let half = length / 2.0;
    let z = [-half, half];
    roadway(out, z);
    for side in [-1.0, 1.0] {
        kerb(out, side, z);
        if distance == Distance::Far {
            plain_side(out, side, z);
        } else {
            truss(out, side, z);
            rail(out, &z.map(|z| [side * CABLE_X, z]));
            // Sparse rail posts from inside the kerb into the rail tube, spaced
            // about 80 m so the row budgets still pay for the whole deck.
            let count = (length / 80.0).floor().max(1.0);
            for k in (0u16..).map(f32::from).take_while(|&k| k < count) {
                let at = length * (k + 0.5) / count - half;
                out.face(
                    &[
                        [side * CABLE_X, KERB[2] - 0.2, at - 0.09],
                        [side * CABLE_X, KERB[2] - 0.2, at + 0.09],
                        [side * CABLE_X, 22.15, at + 0.09],
                        [side * CABLE_X, 22.15, at - 0.09],
                    ],
                    [side, 0.0, 0.0],
                    ORANGE,
                );
            }
        }
        // The deck's end, seen where no tower or bank meets it.
        let x = WEB;
        out.face(
            &[
                [-x, DECK_FLOOR, side * half],
                [x, DECK_FLOOR, side * half],
                [x, ROAD_TOP, side * half],
                [-x, ROAD_TOP, side * half],
            ],
            [0.0, 0.0, side],
            SHADE,
        );
    }
    let apart = if distance == Distance::Far {
        48.0
    } else {
        16.0
    };
    let count = (length / apart).floor();
    for k in (0u16..).map(f32::from).take_while(|&k| k < count) {
        let at = length * (k + 0.5) / count - half;
        for side in [-1.0, 1.0] {
            out.model.lamp([side * CABLE_X, 22.2, at], DECK_LAMP);
        }
    }
}

/// The deck's side as one plain band over `z`.
fn plain_side(out: &mut Parts, side: f32, z: [f32; 2]) {
    let [_, x, top] = KERB;
    let edge = [top, DECK_FLOOR].map(|y| [side * x, y]);
    out.along(edge, z, [side, 0.0], ORANGE);
}

/// The leg tiers: top, width and depth.
const TIERS: [[f32; 3]; 5] = [
    [21.0, 4.0, 6.4],
    [37.0, 3.6, 5.8],
    [51.0, 3.2, 5.0],
    [65.0, 2.9, 4.4],
    [79.0, 2.6, 3.8],
];
/// How high the slope from one tier in to the next rises.
const SHOULDER: f32 = 1.2;
/// How far a leg's ribs stand out of its faces.
const RIB: f32 = 0.3;

/// The portal struts above the deck: top and height.
const STRUTS: [[f32; 2]; 4] = [[38.0, 4.0], [51.5, 3.6], [65.0, 3.4], [79.0, 3.2]];

/// The leg's width at height `y`.
fn leg_width(y: f32) -> f32 {
    TIERS
        .iter()
        .find(|tier| y < tier[0])
        .map_or(TIERS[4][1], |tier| tier[1])
}

/// The near and mid tower, its cables `radius` thick over the saddles.
fn tower(out: &mut Parts, radius: f32) {
    // The pier first, so that a tower short of budget still stands on the floor.
    pier(out);
    for side in [-1.0, 1.0] {
        leg(out, side);
        leg_top(out, side * CABLE_X, radius);
    }
    for [top, height] in STRUTS {
        strut(out, top, height);
    }
    for y in [[3.4, 10.8], [11.2, 18.6]] {
        out.cross_brace(y, 0.45);
    }
    for y in [3.3, 11.0] {
        out.cross_beam([y - 0.5, y + 0.5], 2.2);
    }
    tower_deck(out);
}

/// The leg on one `side`: a single stepped shaft whose corners are cut to broad facets, with a
/// pointed rib up its faces toward the road's ends and its outer face.
fn leg(out: &mut Parts, side: f32) {
    let x = side * CABLE_X;
    let mut rings = Vec::new();
    let mut from = 2.0;
    for [top, w, d] in TIERS {
        for y in [from, top] {
            rings.push(chamfered(x, y, w / 2.0, d / 2.0, [0.26 * w, 0.65]));
        }
        // The rib starts inside the shoulder and dies into the next.
        let foot = from - 0.9 * SHOULDER;
        let (half, face) = (0.17 * w, d / 2.0);
        for end in [-1.0, 1.0] {
            rib(
                out,
                [foot, top],
                [[x - half, end * face], [x + half, end * face]],
                [x, end * (face + RIB)],
            );
        }
        let (half, face) = (0.13 * d, x + side * w / 2.0);
        rib(
            out,
            [foot, top],
            [[face, -half], [face, half]],
            [face + side * RIB, 0.0],
        );
        from = top + SHOULDER;
    }
    out.walls(&rings, ORANGE);
}

/// A rib over `y` on the wall between the points `base`, each an `x` and a `z`, standing out to
/// the ridge `out_to`, its top cut to slope back into the wall.
fn rib(out: &mut Parts, y: [f32; 2], base: [[f32; 2]; 2], ridge: [f32; 2]) {
    let [a, b] = base;
    let at = |[x, z]: [f32; 2], y: f32| [x, y, z];
    let brow = y[1] - 0.5;
    let mid = [f32::midpoint(a[0], b[0]), f32::midpoint(a[1], b[1])];
    for [p, other] in [[a, b], [b, a]] {
        // Walls turned from the sun shade alike, so the paint tells the rib's two sides apart.
        let lean = [p[0] - other[0], 0.0, p[1] - other[1]];
        let colour = if lean[0] + lean[2] > 0.0 {
            SHADE
        } else {
            ORANGE
        };
        out.face(
            &[at(p, y[0]), at(ridge, y[0]), at(ridge, brow), at(p, y[1])],
            lean,
            colour,
        );
    }
    out.face(
        &[at(a, y[1]), at(ridge, brow), at(b, y[1])],
        [ridge[0] - mid[0], 1.0, ridge[1] - mid[1]],
        ORANGE,
    );
}

/// A portal strut: chords above and below a folded panel on both faces, its folds shaded in
/// turn, and a faceted haunch under each end.
fn strut(out: &mut Parts, top: f32, height: f32) {
    const FOLDS: u8 = 6;
    let bottom = top - height;
    let (chord, panel, fold) = (1.6, 0.95, 1.4);
    let reach = 5.4;
    out.across([[-chord, top], [chord, top]], [0.0, 1.0], ORANGE);
    out.across([[-chord, bottom], [chord, bottom]], [0.0, -1.0], ORANGE);
    for face in [-1.0f32, 1.0] {
        let z = |z: f32| face * z;
        out.across(
            [[z(chord), top], [z(chord), top - 0.5]],
            [face, 0.0],
            ORANGE,
        );
        out.across(
            [[z(chord), top - 0.5], [z(panel), top - 0.8]],
            [face, -1.0],
            ORANGE,
        );
        out.across(
            [[z(panel), bottom + 0.8], [z(chord), bottom + 0.5]],
            [face, 1.0],
            ORANGE,
        );
        out.across(
            [[z(chord), bottom + 0.5], [z(chord), bottom]],
            [face, 0.0],
            ORANGE,
        );
        let pitch = 2.0 * reach / f32::from(FOLDS);
        for k in 0..FOLDS {
            let from = pitch * f32::from(k) - reach;
            let ridge = from + pitch / 2.0;
            for (edge, lean, colour) in [(from, -1.0, ORANGE), (from + pitch, 1.0, SHADE)] {
                out.face(
                    &[
                        [edge, bottom + 0.5, z(panel)],
                        [ridge, bottom + 0.5, z(fold)],
                        [ridge, top - 0.5, z(fold)],
                        [edge, top - 0.5, z(panel)],
                    ],
                    [lean, 0.0, face],
                    colour,
                );
            }
        }
    }
    let inner = CABLE_X - leg_width(bottom - 1.0) / 2.0 + 0.1;
    for side in [-1.0, 1.0] {
        haunch(out, side, inner, bottom);
    }
}

/// The haunch under a strut's end at `bottom`, rounding the portal's corner in two facets from
/// the leg's face `inner` out from the middle.
fn haunch(out: &mut Parts, side: f32, inner: f32, bottom: f32) {
    let half = 1.15;
    let edge = [[0.0, 3.0], [0.75, 1.1], [2.2, 0.0]].map(|[u, v]| [side * (inner - u), bottom - v]);
    let [a, b, c] = edge;
    out.along([a, b], [-half, half], [-side, 0.0], ORANGE);
    out.along([b, c], [-half, half], [-side, -1.0], ORANGE);
    for face in [-1.0, 1.0] {
        let z = face * half;
        out.face(
            &[
                [side * inner, bottom, z],
                [a[0], a[1], z],
                [b[0], b[1], z],
                [c[0], c[1], z],
            ],
            [0.0, 0.0, face],
            ORANGE,
        );
    }
}

/// The chamfered concrete fender and the block both legs stand on.
fn pier(out: &mut Parts) {
    let up = [0.0, 1.0, 0.0];
    for (y, hx, hz, colour) in [
        ([0.0, 1.4], 10.0, 4.0, PIER.darker(0.15)),
        ([1.4, 2.8], 9.1, 3.75, PIER),
    ] {
        let ring = |y: f32| chamfered(0.0, y, hx, hz, [2.2, 1.6]);
        out.walls(&[ring(y[0]), ring(y[1])], colour);
        out.face(&ring(y[1]), up, colour);
    }
}

/// The tower's own piece of deck, its walkways passing round the legs on faceted balconies.
fn tower_deck(out: &mut Parts) {
    let half = TOWER[2] / 2.0;
    let z = [-half, half];
    roadway(out, z);
    for side in [-1.0, 1.0] {
        plain_side(out, side, z);
        for end in [-1.0, 1.0] {
            // Where the truss's web stands back beside the tower's plain side.
            let [web, outer] = [WEB, KERB[1]].map(|x| side * x);
            out.face(
                &[
                    [web, DECK_FLOOR, end * half],
                    [outer, DECK_FLOOR, end * half],
                    [outer, ROAD_TOP, end * half],
                    [web, ROAD_TOP, end * half],
                ],
                [0.0, 0.0, end],
                ORANGE,
            );
        }
        let plan = [
            [side * KERB[0], -half],
            [side * 9.6, -2.8],
            [side * 9.6, 2.8],
            [side * KERB[0], half],
        ];
        let level = |y: f32| plan.map(|[x, z]| [x, y, z]);
        out.face(&level(ROAD_TOP), [0.0, 1.0, 0.0], WALK);
        out.face(&level(20.2), [0.0, -1.0, 0.0], SHADE);
        for pair in plan.windows(2) {
            let &[[x0, z0], [x1, z1]] = pair else {
                continue;
            };
            let normal = [side, 0.0, z0 + z1];
            let wall = |y: f32| {
                [
                    [x0, y, z0],
                    [x1, y, z1],
                    [x1, KERB[2], z1],
                    [x0, KERB[2], z0],
                ]
            };
            out.face(&wall(20.2), normal, ORANGE);
            out.face(&wall(ROAD_TOP), normal.map(|v| -v), ORANGE);
        }
        rail(
            out,
            &[
                [side * CABLE_X, -half],
                [side * 9.5, -2.8],
                [side * 9.5, 2.8],
                [side * CABLE_X, half],
            ],
        );
    }
}

/// The cable bending over the leg at `x`, from one span's end to the next.
fn saddle(out: &mut Parts, x: f32, radius: f32, sides: u8) {
    let half = TOWER[2] / 2.0;
    let rings = [
        (-half, CABLE_AT_TOWER),
        (0.0, CABLE_OVER_SADDLE),
        (half, CABLE_AT_TOWER),
    ]
    .map(|(z, y)| cable_ring(x, y, z, radius, sides, TOWER[1]));
    cable(out, &rings, Caps::Neither);
}

/// A leg's top at `x`: a flared cornice, the housing tapering to its beacon, and the cable bending
/// over inside it.
fn leg_top(out: &mut Parts, x: f32, radius: f32) {
    let rings = [
        [77.6, 0.85, 1.2],
        [78.3, 1.6, 2.35],
        [79.1, 1.6, 2.35],
        [79.8, 0.9, 1.5],
        [81.4, 0.45, 0.75],
        [81.5, 0.2, 0.2],
        [TOWER[1], 0.0, 0.0],
    ]
    .map(|[y, hx, hz]| rect(x, y, hx, hz));
    out.walls(&rings, ORANGE);
    saddle(out, x, radius, cable_sides(Distance::Near));
    out.model.lamp([x, TOWER[1], 0.0], BEACON_LAMP);
}

/// The far tower: legs of two tiers, four struts, one cross, the pier and the deck.
fn far_tower(out: &mut Parts) {
    let block = |y: f32| rect(0.0, y, 9.8, 3.9);
    out.walls(&[block(0.0), block(2.5)], PIER);
    out.face(&block(2.5), [0.0, 1.0, 0.0], PIER);
    for side in [-1.0, 1.0] {
        let x = side * CABLE_X;
        let rings = [
            [2.0, 1.95, 3.3],
            [37.0, 1.8, 3.0],
            [38.5, 1.5, 2.4],
            [79.2, 1.4, 2.2],
            [TOWER[1], 0.0, 0.0],
        ]
        .map(|[y, hx, hz]| rect(x, y, hx, hz));
        out.walls(&rings, ORANGE);
        let radius = rods(Distance::Far).0;
        saddle(out, x, radius, cable_sides(Distance::Far));
        out.model.lamp([x, TOWER[1], 0.0], BEACON_LAMP);
    }
    for [top, height] in STRUTS {
        out.cross_beam([top - height, top], 1.6);
    }
    out.cross_brace([3.0, 18.6], 0.7);
    let z = [-TOWER[2] / 2.0, TOWER[2] / 2.0];
    roadway(out, z);
    for side in [-1.0, 1.0] {
        kerb(out, side, z);
        plain_side(out, side, z);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::solid::{cross, dot};
    use crate::testing::{CheckOpts, check_recipe, recipe_case};
    use stunt_core::world::OpenModelMesh;

    const SPANS: [(Span, &str); 4] = [
        (Span::Side, "side"),
        (Span::Upper, "upper"),
        (Span::Middle, "middle"),
        (Span::Lower, "lower"),
    ];
    const TOWER_BOX: [f32; 3] = [20.0, 83.0, 8.0];
    const DECK_BOX: [f32; 3] = [13.8, 3.7, 184.0];

    /// The box of a span's rows that start at world height 20.
    fn span_box(span: Span) -> [f32; 3] {
        let design = span.design();
        [3.0, design.top - 20.0, design.length]
    }

    fn build(row: &str, size: [f32; 3], budget: u32) -> OpenModelMesh {
        let site = Site {
            size,
            seed: 0,
            budget,
        };
        build_row(SuspensionBridge::NAME, crate::testing::toml_row(row), &site)
            .unwrap_or_else(|err| panic!("{row}: {err}"))
    }

    fn cable_row(span: &str, distance: &str) -> String {
        format!(r#"{{ kind = "cable", span = "{span}", distance = "{distance}" }}"#)
    }

    fn corners(mesh: &OpenModelMesh) -> impl Iterator<Item = [f32; 3]> + '_ {
        mesh.triangles.iter().flat_map(|(t, _)| t.iter().copied())
    }

    /// The mean height and `x` of the corners at `z` that `keep` takes.
    fn section(mesh: &OpenModelMesh, z: f32, keep: impl Fn([f32; 3]) -> bool) -> [f32; 2] {
        let mut seen: Vec<[f32; 3]> = Vec::new();
        for c in corners(mesh).filter(|&c| (c[2] - z).abs() < 1e-3 && keep(c)) {
            if !seen.contains(&c) {
                seen.push(c);
            }
        }
        assert!(!seen.is_empty(), "no section at z {z}");
        let n = seen.len() as f32;
        [1, 0].map(|a| seen.iter().map(|c| c[a]).sum::<f32>() / n)
    }

    #[test]
    fn rows_fit_their_boxes() {
        let cases = [
            recipe_case("tower", r#"{ kind = "tower", distance = "near" }"#),
            recipe_case("far-tower", r#"{ kind = "tower", distance = "far" }"#),
            recipe_case("deck", r#"{ kind = "deck", distance = "near" }"#),
            recipe_case("far-deck", r#"{ kind = "deck", distance = "far" }"#),
            recipe_case(
                "side",
                r#"{ kind = "cable", span = "side", distance = "near" }"#,
            ),
            recipe_case(
                "upper",
                r#"{ kind = "cable", span = "upper", distance = "far" }"#,
            ),
            recipe_case(
                "lower",
                r#"{ kind = "cable", span = "lower", distance = "mid" }"#,
            ),
        ];
        check_recipe::<SuspensionBridge>(
            &cases,
            &[(471, 0), (8, 1)],
            CheckOpts {
                fit: SuspensionBridge::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn neighbouring_cable_spans_meet() {
        for distance in ["near", "mid", "far"] {
            // Each span's low and high end, in world heights.
            let ends = SPANS.map(|(span, name)| {
                let size = span_box(span);
                let mesh = build(&cable_row(name, distance), size, 200);
                [-0.5, 0.5].map(|t| {
                    let [y, x] = section(&mesh, t * size[2], |_| true);
                    [y + 20.0, x]
                })
            });
            let [side, upper, middle, lower] = ends;
            for (a, b) in [
                (lower[1], middle[0]),
                (middle[1], upper[0]),
                (upper[1], side[1]),
            ] {
                assert!(
                    (a[0] - b[0]).abs() < 0.1 && (a[1] - b[1]).abs() < 0.1,
                    "{distance}: {a:?} {b:?}"
                );
            }
        }
    }

    /// A box that starts lower hangs the cable at the same world height.
    #[test]
    fn a_cable_hangs_from_the_box_top() {
        let row = cable_row("upper", "near");
        let size = span_box(Span::Upper);
        let deeper = [size[0], size[1] + 0.2, size[2]];
        let y = |size: [f32; 3]| section(&build(&row, size, 200), size[2] / 2.0, |_| true)[0];
        assert!((y(deeper) - y(size) - 0.2).abs() < 1e-3);
    }

    #[test]
    fn the_tower_cable_meets_the_span_cables() {
        for distance in ["near", "mid", "far"] {
            let row = format!(r#"{{ kind = "tower", distance = "{distance}" }}"#);
            let mesh = build(&row, TOWER_BOX, 2000);
            for side in [-1.0, 1.0] {
                for end in [-4.0, 4.0] {
                    let [y, x] = section(&mesh, end, |c| c[1] > 70.0 && c[0] * side > 0.0);
                    assert!((y - CABLE_AT_TOWER).abs() < 0.1, "{distance}: {y}");
                    assert!((x - side * CABLE_X).abs() < 0.1, "{distance}: {x}");
                }
            }
        }
    }

    #[test]
    fn every_hanger_meets_its_cable() {
        for (span, name) in SPANS {
            for (distance, level) in [
                ("near", Distance::Near),
                ("mid", Distance::Mid),
                ("far", Distance::Far),
            ] {
                let size = span_box(span);
                let mesh = build(&cable_row(name, distance), size, 200);
                let mut tops: Vec<[f32; 3]> = Vec::new();
                for (t, _) in &mesh.triangles {
                    if t.iter().any(|c| c[1].abs() < 1e-3) {
                        tops.extend(t.iter().filter(|c| c[1] > 1e-3));
                    }
                }
                assert!(!tops.is_empty(), "{name} {distance}");
                for top in &tops {
                    let axis = cable_height(span, top[2]) - 20.0;
                    assert!(
                        (top[1] - axis).abs() < 0.5 * rods(level).0,
                        "{name} {distance}: hanger top {top:?}, cable at {axis}"
                    );
                }
                let design = span.design();
                let hangers = if level == Distance::Far {
                    design.hangers / 2
                } else {
                    design.hangers
                };
                let caps = if span == Span::Side {
                    u32::from(cable_sides(level)) - 2
                } else {
                    0
                };
                let cable = 2 * u32::from(cable_sides(level)) * u32::from(SEGMENTS) + caps;
                // The centre-tie housing: two chamfered bands of eight sides and its caps.
                let housing = if span == Span::Lower { 44 } else { 0 };
                assert_eq!(
                    mesh.triangles.len(),
                    (cable + 6 * u32::from(hangers) + housing) as usize,
                    "{name} {distance}"
                );
            }
        }
    }

    /// A [`Span::Lower`] span carries the tan centre-tie housing at its low end, between the
    /// kerb's level (1.2 over a box starting at world 20) and just above the cable; no other
    /// span carries that colour anywhere.
    #[test]
    fn lower_spans_carry_the_centre_tie_housing_at_their_low_end() {
        let centroid = |t: &[[f32; 3]; 3]| {
            std::array::from_fn::<f32, 3, _>(|a| t.iter().map(|c| c[a]).sum::<f32>() / 3.0)
        };
        let housing = [PIER.0, PIER.darker(0.35).0];
        for (distance, level) in [
            ("near", Distance::Near),
            ("mid", Distance::Mid),
            ("far", Distance::Far),
        ] {
            let size = span_box(Span::Lower);
            let low_end = -size[2] / 2.0 + 4.0;
            let mesh = build(&cable_row("lower", distance), size, 200);
            assert_eq!(
                mesh.corner_colours.len(),
                mesh.triangles.len(),
                "{distance}"
            );
            let colour = |i: usize| mesh.corner_colours[i][0];
            assert!(
                mesh.triangles
                    .iter()
                    .enumerate()
                    .any(|(i, (t, _))| colour(i) == PIER.0 && centroid(t)[2] < low_end),
                "{distance}: no housing-coloured geometry at the low end"
            );
            let top = CABLE_AT_MID + rods(level).0 + 0.38 - 20.0;
            for (i, (t, _)) in mesh.triangles.iter().enumerate() {
                let at_low_end = centroid(t)[2] < low_end;
                assert!(
                    !housing.contains(&colour(i)) || at_low_end,
                    "{distance}: housing colour away from the low end {t:?}"
                );
                if housing.contains(&colour(i)) {
                    for corner in t {
                        assert!(
                            corner[1] >= KERB[2] - 20.0 - 1e-3 && corner[1] <= top + 1e-3,
                            "{distance}: housing corner {corner:?}"
                        );
                    }
                }
            }
            for (span, name) in SPANS {
                if span == Span::Lower {
                    continue;
                }
                let other = build(&cable_row(name, distance), span_box(span), 200);
                assert_eq!(other.corner_colours.len(), other.triangles.len(), "{name}");
                assert!(
                    other
                        .corner_colours
                        .iter()
                        .all(|c| !housing.contains(&c[0])),
                    "{distance} {name}: carries the housing colour"
                );
            }
        }
    }

    /// The real rows lose no part to their budgets and stay inside their boxes.
    #[test]
    fn real_rows_are_whole_and_inside_their_boxes() {
        let mut rows = vec![
            (
                r#"{ kind = "tower", distance = "near" }"#.to_owned(),
                TOWER_BOX,
                2000,
            ),
            (
                r#"{ kind = "tower", distance = "mid" }"#.to_owned(),
                TOWER_BOX,
                2000,
            ),
            (
                r#"{ kind = "tower", distance = "far" }"#.to_owned(),
                TOWER_BOX,
                200,
            ),
            (
                r#"{ kind = "deck", distance = "near" }"#.to_owned(),
                DECK_BOX,
                200,
            ),
            (
                r#"{ kind = "deck", distance = "mid" }"#.to_owned(),
                DECK_BOX,
                200,
            ),
            (
                r#"{ kind = "deck", distance = "far" }"#.to_owned(),
                DECK_BOX,
                200,
            ),
        ];
        // The 384 m main deck, at every distance.
        let main_deck = [DECK[0], DECK[1], 2.0 * HALF_MAIN];
        for distance in ["near", "mid", "far"] {
            rows.push((
                format!(r#"{{ kind = "deck", distance = "{distance}" }}"#),
                main_deck,
                200,
            ));
        }
        for (span, name) in SPANS {
            rows.push((cable_row(name, "near"), span_box(span), 200));
            rows.push((cable_row(name, "mid"), span_box(span), 200));
            rows.push((cable_row(name, "far"), span_box(span), 200));
        }
        for (row, size, budget) in rows {
            let mesh = build(&row, size, budget);
            assert_eq!(
                mesh.triangles.len(),
                build(&row, size, 100_000).triangles.len(),
                "{row}: the budget drops a part"
            );
            for c in corners(&mesh) {
                assert!(
                    c[0].abs() <= size[0] / 2.0 + 1e-3
                        && c[1] >= -1e-3
                        && c[1] <= size[1] + 1e-3
                        && c[2].abs() <= size[2] / 2.0 + 1e-3,
                    "{row}: {c:?} outside {size:?}"
                );
            }
        }
    }

    /// The parts leave out the faces no eye meets, so from outside a face's front always hides
    /// the backs behind it: here over a tower with the deck and cable spans that meet it, and at
    /// mid-span under the centre-tie housings the [`Span::Lower`] spans carry.
    #[test]
    fn no_eye_sees_into_the_open_parts() {
        for distance in ["near", "far"] {
            let mut scene: Vec<[[f32; 3]; 3]> = Vec::new();
            let mut place = |row: &str, size: [f32; 3], at: [f32; 3], turn: f32| {
                scene.extend(build(row, size, 2000).triangles.iter().map(|(t, _)| {
                    t.map(|[x, y, z]| [turn * x + at[0], y + at[1], turn * z + at[2]])
                }));
            };
            let row = |kind: &str| format!(r#"{{ kind = "{kind}", distance = "{distance}" }}"#);
            place(&row("tower"), TOWER_BOX, [0.0; 3], 1.0);
            for end in [-1.0, 1.0] {
                let deck_at = [0.0, DECK_FLOOR, end * (4.0 + DECK_BOX[2] / 2.0)];
                place(&row("deck"), DECK_BOX, deck_at, 1.0);
                for side in [-1.0, 1.0] {
                    let size = span_box(Span::Side);
                    let at = [side * CABLE_X, 20.0, end * (4.0 + size[2] / 2.0)];
                    place(&cable_row("side", distance), size, at, -end);
                }
            }
            let mut rng = Rng::new(0, "eyes");
            for _ in 0..4000 {
                let mut share = |lo: f32, hi: f32| rng.range(lo, hi);
                let target = [share(-10.0, 10.0), share(0.0, 83.0), share(-12.0, 12.0)];
                let (turn, rise) = (share(0.0, std::f32::consts::TAU), share(-0.6, 0.9));
                let back = [turn.cos() * rise.cos(), rise.sin(), turn.sin() * rise.cos()];
                let eye: [f32; 3] = std::array::from_fn(|k| target[k] + 250.0 * back[k]);
                // The sea hides the pier's open foot.
                if eye[1] < 0.5 {
                    continue;
                }
                let ray = back.map(|v| -v);
                let nearest = scene
                    .iter()
                    .filter_map(|&t| hit(eye, ray, t))
                    .min_by(|a, b| a.0.total_cmp(&b.0));
                if let Some((far, front)) = nearest {
                    let twin = scene
                        .iter()
                        .filter_map(|&t| hit(eye, ray, t))
                        .any(|(other, front)| front && other < far + 0.02);
                    assert!(
                        front || twin,
                        "{distance}: from {eye:?} the back shows at {:?}",
                        std::array::from_fn::<f32, 3, _>(|k| eye[k] + far * ray[k])
                    );
                }
            }
        }
        // At mid-span: the Lower spans from both towers meet there, their centre-tie housings
        // overhanging the kerb of the main deck below them, seen from outboard and below.
        for distance in ["near", "far"] {
            let mut scene: Vec<[[f32; 3]; 3]> = Vec::new();
            let mut place = |row: &str, size: [f32; 3], at: [f32; 3], turn: f32| {
                scene.extend(build(row, size, 2000).triangles.iter().map(|(t, _)| {
                    t.map(|[x, y, z]| [turn * x + at[0], y + at[1], turn * z + at[2]])
                }));
            };
            let row = |kind: &str| format!(r#"{{ kind = "{kind}", distance = "{distance}" }}"#);
            place(
                &row("deck"),
                [DECK[0], DECK[1], 2.0 * HALF_MAIN],
                [0.0, DECK_FLOOR, 0.0],
                1.0,
            );
            for end in [-1.0, 1.0] {
                for side in [-1.0, 1.0] {
                    let size = span_box(Span::Lower);
                    let at = [side * CABLE_X, 20.0, end * size[2] / 2.0];
                    place(&cable_row("lower", distance), size, at, end);
                }
            }
            let mut rng = Rng::new(0, "mid-span eyes");
            for _ in 0..4000 {
                let mut share = |lo: f32, hi: f32| rng.range(lo, hi);
                let pick = |share: &mut dyn FnMut(f32, f32) -> f32| {
                    if share(0.0, 1.0) < 0.5 { -1.0 } else { 1.0 }
                };
                let (side, end) = (pick(&mut share), pick(&mut share));
                // A point on a housing's underside where it overhangs the deck's edge.
                let target = [
                    side * (CABLE_X + share(0.5, 0.7)),
                    KERB[2],
                    end * 1.7 + end * share(-1.0, 1.0),
                ];
                let eye = [
                    target[0] + side * share(3.0, 10.0),
                    target[1] - share(8.0, 18.0),
                    target[2] + share(-10.0, 10.0),
                ];
                let into = std::array::from_fn(|k| target[k] - eye[k]);
                let len = into.iter().map(|v| v * v).sum::<f32>().sqrt();
                let ray = into.map(|v| v / len);
                let nearest = scene
                    .iter()
                    .filter_map(|&t| hit(eye, ray, t))
                    .min_by(|a, b| a.0.total_cmp(&b.0));
                if let Some((far, front)) = nearest {
                    let twin = scene
                        .iter()
                        .filter_map(|&t| hit(eye, ray, t))
                        .any(|(other, front)| front && other < far + 0.02);
                    assert!(
                        front || twin,
                        "{distance}: from {eye:?} the back shows at {:?}",
                        std::array::from_fn::<f32, 3, _>(|k| eye[k] + far * ray[k])
                    );
                }
            }
        }
    }

    /// How far along `ray` from `eye` the triangle lies, and whether its front faces the eye.
    fn hit(eye: [f32; 3], ray: [f32; 3], [a, b, c]: [[f32; 3]; 3]) -> Option<(f32, bool)> {
        let less = |p: [f32; 3], q: [f32; 3]| -> [f32; 3] { std::array::from_fn(|k| p[k] - q[k]) };
        let (u, v, w) = (less(b, a), less(c, a), less(eye, a));
        let normal = cross(u, v);
        let slope = -dot(ray, normal);
        if slope.abs() < 1e-9 {
            return None;
        }
        let far = dot(w, normal) / slope;
        let turn = cross(w, ray);
        let (s, t) = (dot(v, turn) / slope, -dot(u, turn) / slope);
        (far > 0.0 && s >= 0.0 && t >= 0.0 && s + t <= 1.0).then_some((far, slope > 0.0))
    }

    /// The near deck's hand rail is carried on posts out of the kerb, sparsely
    /// enough that a 200-triangle row still pays for the whole deck.
    #[test]
    fn the_deck_rail_stands_on_posts_from_the_kerb() {
        for (size, want) in [
            (DECK_BOX, 2.0f32),
            ([DECK[0], DECK[1], 2.0 * HALF_MAIN], 4.0),
        ] {
            let mesh = build(r#"{ kind = "deck", distance = "near" }"#, size, 200);
            assert!(
                mesh.triangles.len() <= 200,
                "deck of {} m is {} triangles, over the row budget",
                size[2],
                mesh.triangles.len()
            );
            for side in [-1.0f32, 1.0] {
                let mut posts: Vec<f32> = Vec::new();
                for (corners, _) in &mesh.triangles {
                    let world: Vec<[f32; 3]> = corners
                        .iter()
                        .map(|c| [c[0], c[1] + DECK_FLOOR, c[2]])
                        .collect();
                    let ys: Vec<f32> = world.iter().map(|c| c[1]).collect();
                    let zs: Vec<f32> = world.iter().map(|c| c[2]).collect();
                    let is_post = world.iter().all(|c| (c[0] - side * CABLE_X).abs() < 0.01)
                        && ys.iter().fold(f32::MAX, |a, &b| a.min(b)) <= KERB[2]
                        && ys.iter().fold(f32::MIN, |a, &b| a.max(b)) >= 22.02
                        && zs.iter().fold(f32::MIN, |a, &b| a.max(b))
                            - zs.iter().fold(f32::MAX, |a, &b| a.min(b))
                            < 0.3;
                    if is_post {
                        let at = zs.iter().sum::<f32>() / zs.len() as f32;
                        if posts.iter().all(|&p| (p - at).abs() > 1.0) {
                            posts.push(at);
                        }
                    }
                }
                assert!(
                    posts.len() as f32 >= want,
                    "{} m deck side {side}: {} rail posts, want at least {want}",
                    size[2],
                    posts.len()
                );
            }
        }
    }

    /// The whole near bridge, 16 cable spans, two towers and three decks, stays cheap.
    #[test]
    fn the_near_bridge_stays_cheap() {
        let tris = |row: &str, size: [f32; 3]| build(row, size, 2000).triangles.len();
        let tower = tris(r#"{ kind = "tower", distance = "near" }"#, TOWER_BOX);
        let deck = r#"{ kind = "deck", distance = "near" }"#;
        let main = tris(deck, [DECK[0], DECK[1], 2.0 * HALF_MAIN]);
        let decks = main + 2 * tris(deck, DECK_BOX);
        let cables: usize = SPANS
            .iter()
            .map(|&(span, name)| 4 * tris(&cable_row(name, "near"), span_box(span)))
            .sum();
        assert!(main <= 200, "the main deck's {main} triangles");
        let total = 2 * tower + decks + cables;
        assert!(
            total <= 4300,
            "{tower} a tower, {decks} the decks, {cables} the cables"
        );
    }
}
