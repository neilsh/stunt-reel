//! Tents (#2870): a low ridge tent, a round striped pavilion with a porch, a broad sixteen-sided
//! big top with quarter-pole pennons and a painted tipi, all of our own design and facing `+z`.

use serde::Deserialize;

use crate::parts::mark::on_points;
use crate::prelude::*;
use crate::solid::{SideShading, facing, rod};

mod camo;

/// The tent recipe.
#[derive(Clone, Copy, Debug)]
pub struct Tent;

/// Which tent a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A low tent with upright side walls under a sagging ridge.
    Ridge,
    /// A round twelve-panel tent with a swept roof and a gabled porch.
    Pavilion,
    /// A broad, low sixteen-panel big top with a king pole and quarter-pole pennons.
    BigTop,
    /// A ten-sided hide cone on crossed poles.
    Tipi,
}

/// An extra a tent row may add.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Feature {
    /// End poles and guy lines on a ridge tent, and door flaps on a plain one.
    Guys,
    /// Faceted camouflage cloth on a ridge tent.
    Camo,
}

/// The two cloths of a pavilion's panels.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Stripes {
    /// Red and white.
    RedWhite,
    /// Green and white.
    GreenWhite,
    /// Green and tan.
    GreenTan,
}

impl Stripes {
    fn colours(self) -> [Colour; 2] {
        match self {
            Self::RedWhite => [swatch::RED, swatch::WHITE],
            Self::GreenWhite => [swatch::GREEN, swatch::WHITE],
            Self::GreenTan => [swatch::GREEN, swatch::SAND],
        }
    }
}

/// What a tent row says.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which tent it is.
    pub kind: Kind,
    /// The extra features its kind draws.
    #[serde(default)]
    pub features: Vec<Feature>,
    /// A pavilion's cloths; red and white when not named.
    #[serde(default)]
    pub stripes: Option<Stripes>,
}

/// Lays out shares of the row's box: `x` across, `y` up from the floor, `z` from back to front.
#[derive(Clone, Copy)]
struct Cx {
    b: Box3,
}

impl Cx {
    fn p(self, x: f32, y: f32, z: f32) -> [f32; 3] {
        self.b.point_at([x, y, z])
    }

    /// The flat convex polygon through the shares `points`, facing `out`.
    fn face(self, points: &[[f32; 3]], out: [f32; 3]) -> Solid {
        let ring: Vec<[f32; 3]> = points.iter().map(|&[x, y, z]| self.p(x, y, z)).collect();
        facing(&ring, out)
    }

    /// The same polygon seen from both sides.
    fn sheet(self, points: &[[f32; 3]], out: [f32; 3]) -> Solid {
        let mut sheet = self.face(points, out);
        sheet.append(self.face(points, [-out[0], -out[1], -out[2]]));
        sheet
    }

    /// Paints the convex ring through the shares `points` on the cloth within `reach` of the
    /// box's length facing `out`, in black: a doorway.
    fn doorway(
        self,
        m: &mut Model,
        budget: &mut Budget,
        points: &[[f32; 3]],
        out: [f32; 3],
        reach: f32,
    ) {
        let ring: Vec<[f32; 3]> = points.iter().map(|&[x, y, z]| self.p(x, y, z)).collect();
        let length = self.b.size()[2];
        on_points(&ring, out, reach * length, swatch::BLACK).lay(m, budget);
    }

    /// A three-sided bar between the shares `a` and `b`, `r` a share of the height.
    fn bar(self, a: [f32; 3], b: [f32; 3], r: f32) -> Solid {
        let height = self.b.size()[1];
        rod(
            self.p(a[0], a[1], a[2]),
            self.p(b[0], b[1], b[2]),
            r * height,
            3,
        )
    }
}

/// Adds `solid` in `colour` to `m` when `budget` can pay for it, and says
/// whether it did.
fn add(m: &mut Model, budget: &mut Budget, solid: Solid, colour: Colour) -> bool {
    m.try_add_solid(budget, solid, colour, Look::Flat)
}

/// Upright side walls under a sagging ridge; `guys` adds end poles, lines and door flaps, and
/// draws the body short enough to leave the lines room.
fn ridge(cx: Cx, guys: bool, budget: &mut Budget, m: &mut Model) {
    let [z0, z1] = if guys { [0.125, 0.87] } else { [0.0, 1.0] };
    // The eaves, the ridge's ends and sag, and the door's peak: without end poles the cloth
    // itself reaches the box's top.
    let [low, high, sag, peak] = if guys {
        [0.24, 0.97, 0.84, 0.80]
    } else {
        [0.247, 1.0, 0.866, 0.825]
    };
    let cloth = swatch::OLIVE_DRAB;
    let (mut roof, mut walls) = (Solid::default(), Solid::default());
    for (eave, foot, out) in [(0.0, 0.05, -1.0), (1.0, 0.95, 1.0)] {
        for (za, ya, zb, yb) in [(z0, high, 0.5, sag), (0.5, sag, z1, high)] {
            roof.append(cx.face(
                &[
                    [eave, low, za],
                    [0.5, ya, za],
                    [0.5, yb, zb],
                    [eave, low, zb],
                ],
                [out, 1.0, 0.0],
            ));
        }
        walls.append(cx.face(
            &[
                [foot, 0.0, z0],
                [eave, low, z0],
                [eave, low, z1],
                [foot, 0.0, z1],
            ],
            [out, 0.0, 0.0],
        ));
    }
    add(m, budget, roof, cloth);
    add(m, budget, walls, cloth.darker(0.30));
    let mut ends = Solid::default();
    for (z, out) in [(z0, -1.0), (z1, 1.0)] {
        ends.append(cx.face(
            &[
                [0.05, 0.0, z],
                [0.0, low, z],
                [0.5, high, z],
                [1.0, low, z],
                [0.95, 0.0, z],
            ],
            [0.0, 0.0, out],
        ));
    }
    let has_ends = add(m, budget, ends, cloth.darker(0.15));
    let door = [[0.34, 0.0, z1], [0.5, peak, z1], [0.66, 0.0, z1]];
    if has_ends {
        cx.doorway(m, budget, &door, [0.0, 0.0, 1.0], 0.003);
    }
    if !guys {
        return;
    }
    let mut flaps = Solid::default();
    for (near, far) in [(0.34, 0.17), (0.66, 0.83)] {
        flaps.append(cx.sheet(
            &[[0.5, peak, z1], [near, 0.0, z1], [far, 0.02, z1 + 0.055]],
            [0.0, 0.0, 1.0],
        ));
    }
    add(m, budget, flaps, swatch::SAND.darker(0.20));
    for z in [z0 - 0.006, z1 + 0.006] {
        add(
            m,
            budget,
            cx.bar([0.5, 0.0, z], [0.5, 1.0, z], 0.02),
            swatch::DARK_WOOD,
        );
    }
    for (z, peg) in [(z0, 0.004), (z1, 0.996)] {
        for x in [0.03, 0.97] {
            add(
                m,
                budget,
                cx.bar([0.5, 0.95, z], [x, 0.01, peg], 0.01),
                swatch::SAND,
            );
        }
    }
}

/// The `z` share of the pavilion's centre: the porch takes the rest of the box in front.
const PAVILION_Z: f32 = 0.3214;

/// The corner `i` of the pavilion's twelve-sided ring at height `y`, `r` a share of the width.
fn pavilion_corner(i: u8, y: f32, r: f32) -> [f32; 3] {
    let a = (15.0 + 30.0 * f32::from(i)).to_radians();
    let flat = 15.0f32.to_radians().cos();
    [
        0.5 + r * a.cos() / flat,
        y,
        PAVILION_Z + 2.0 * PAVILION_Z * r * a.sin() / flat,
    ]
}

/// Round striped walls, a swept roof with a pointed valance and pennon, and a gabled porch on two
/// poles.
fn pavilion(cx: Cx, stripes: Stripes, budget: &mut Budget, m: &mut Model) {
    let cloths = stripes.colours();
    let peak = [0.5, 0.965, PAVILION_Z];
    let mut has_walls = true;
    for (first, colour) in (0u8..).zip(cloths) {
        let (mut walls, mut roof, mut valance) =
            (Solid::default(), Solid::default(), Solid::default());
        for i in (first..12).step_by(2) {
            let mid = (30.0 + 30.0 * f32::from(i)).to_radians();
            let out = [mid.cos(), 0.0, mid.sin()];
            let up = [mid.cos(), 1.0, mid.sin()];
            let c = |y: f32, r: f32| [pavilion_corner(i, y, r), pavilion_corner(i + 1, y, r)];
            let ([g0, g1], [e0, e1]) = (c(0.0, 0.44), c(0.56, 0.40));
            walls.append(cx.face(&[g0, g1, e1, e0], out));
            let ([v0, v1], [k0, k1]) = (c(0.58, 0.50), c(0.76, 0.20));
            roof.append(cx.face(&[v0, v1, k1, k0], up));
            roof.append(cx.face(&[k0, k1, peak], up));
            let drop = [
                f32::midpoint(v0[0], v1[0]),
                0.50,
                f32::midpoint(v0[2], v1[2]),
            ];
            valance.append(cx.sheet(&[v0, v1, drop], out));
        }
        has_walls &= add(m, budget, walls, colour);
        add(m, budget, roof, colour);
        add(m, budget, valance, colour);
    }
    for (eave, colour) in [0.22f32, 0.78].into_iter().zip(cloths) {
        add(m, budget, porch_slope(cx, eave), colour);
    }
    if has_walls {
        cx.doorway(
            m,
            budget,
            &[
                [0.37, 0.0, 0.616],
                [0.63, 0.0, 0.616],
                [0.63, 0.36, 0.608],
                [0.5, 0.46, 0.604],
                [0.37, 0.36, 0.608],
            ],
            [0.0, 0.0, 1.0],
            0.05,
        );
    }
    for x in [0.25, 0.75] {
        add(
            m,
            budget,
            cx.bar([x, 0.0, 0.98], [x, 0.42, 0.98], 0.008),
            swatch::WOOD,
        );
    }
    let mast = cx.bar([0.5, 0.95, PAVILION_Z], [0.5, 1.0, PAVILION_Z], 0.008);
    add(m, budget, mast, swatch::WOOD);
    let pennon = cx.sheet(
        &[
            [0.5, 0.998, PAVILION_Z],
            [0.5, 0.955, PAVILION_Z],
            [0.80, 0.972, PAVILION_Z - 0.04],
        ],
        [0.0, 0.0, 1.0],
    );
    add(m, budget, pennon, swatch::GOLD);
}

/// One thin slope of the porch roof, from its eave at the `x` share `eave` up to the ridge.
fn porch_slope(cx: Cx, eave: f32) -> Solid {
    let section = |z: f32| {
        vec![
            cx.p(eave, 0.40, z),
            cx.p(0.5, 0.51, z),
            cx.p(0.5, 0.545, z),
            cx.p(eave, 0.435, z),
        ]
    };
    Solid::loft(
        &[section(0.58), section(1.0)],
        Caps::Both,
        SideShading::Faceted,
    )
    .unwrap_or_default()
}

/// The corner `i` of the big top's sixteen-sided ring at height `y`, `r` a share of the diameter;
/// the face from corner 0 to 1 faces `+z`.
fn bigtop_corner(i: u8, y: f32, r: f32) -> [f32; 3] {
    let a = (78.75 + 22.5 * f32::from(i)).to_radians();
    let flat = 11.25f32.to_radians().cos();
    [
        0.5 + 0.5 * r * a.cos() / flat,
        y,
        0.5 + 0.5 * r * a.sin() / flat,
    ]
}

/// A broad, low big top: red and white swept panels over a pointed valance, a king pole and four
/// quarter poles with pennons through the roof, a tan flap porch on `+z` and guy rods to the edges.
/// The king pole, the tall poles and the first guys go in early so a floor budget still fills the box.
fn big_top(cx: Cx, budget: &mut Budget, m: &mut Model) {
    let cloths = [swatch::RED, swatch::WHITE];
    let peak = [0.5, 0.74, 0.5];
    let mut has_walls = true;
    for (first, colour) in (0u8..).zip(cloths) {
        let (mut walls, mut roof, mut valance) =
            (Solid::default(), Solid::default(), Solid::default());
        for i in (first..16).step_by(2) {
            let mid = (90.0 + 22.5 * f32::from(i)).to_radians();
            let out = [mid.cos(), 0.0, mid.sin()];
            let up = [mid.cos(), 1.0, mid.sin()];
            let c = |y: f32, r: f32| [bigtop_corner(i, y, r), bigtop_corner(i + 1, y, r)];
            let ([g0, g1], [w0, w1], [e0, e1], [k0, k1]) =
                (c(0.0, 0.72), c(0.28, 0.72), c(0.30, 0.78), c(0.52, 0.34));
            walls.append(cx.face(&[g0, g1, w1, w0], out));
            walls.append(cx.face(&[w0, w1, e1, e0], up));
            roof.append(cx.face(&[e0, e1, k1, k0], up));
            roof.append(cx.face(&[k0, k1, peak], up));
            let drop = [
                f32::midpoint(e0[0], e1[0]),
                0.20,
                f32::midpoint(e0[2], e1[2]),
            ];
            valance.append(cx.sheet(&[e0, e1, drop], out));
        }
        has_walls &= add(m, budget, walls, colour);
        add(m, budget, roof, colour);
        add(m, budget, valance, colour);
    }
    add(
        m,
        budget,
        cx.bar([0.5, 0.02, 0.5], [0.5, 0.95, 0.5], 0.012),
        swatch::DARK_WOOD,
    );
    // (angle, top, pennon colour): the two front quarter poles reach the top of the box.
    let quarters = [
        (45.0f32, 1.0f32, swatch::GOLD),
        (135.0, 1.0, swatch::RED),
        (225.0, 0.88, swatch::GOLD),
        (315.0, 0.92, swatch::RED),
    ];
    let quarter_at = |angle: f32, y: f32| {
        let a = angle.to_radians();
        [0.5 + 0.20 * a.cos(), y, 0.5 + 0.20 * a.sin()]
    };
    for &(angle, top, _) in quarters.iter().take(2) {
        add(
            m,
            budget,
            cx.bar(quarter_at(angle, 0.40), quarter_at(angle, top), 0.008),
            swatch::WOOD,
        );
    }
    // Eight guys from the eave to pegs on the box's edges, none straight ahead of the porch.
    for k in 0..8u8 {
        let a = (22.5 + 45.0 * f32::from(k)).to_radians();
        let (cos, sin) = (a.cos(), a.sin());
        let reach = 0.496 / cos.abs().max(sin.abs());
        let anchor = [0.5 + 0.39 * cos, 0.30, 0.5 + 0.39 * sin];
        let foot = [0.5 + reach * cos, 0.015, 0.5 + reach * sin];
        add(m, budget, cx.bar(anchor, foot, 0.003), swatch::SAND);
        add(
            m,
            budget,
            cx.bar([foot[0], 0.0, foot[2]], [foot[0], 0.05, foot[2]], 0.005),
            swatch::DARK_WOOD,
        );
    }
    for &(angle, top, colour) in &quarters {
        if top < 1.0 {
            add(
                m,
                budget,
                cx.bar(quarter_at(angle, 0.40), quarter_at(angle, top), 0.008),
                swatch::WOOD,
            );
        }
        let a = angle.to_radians();
        let head = quarter_at(angle, top);
        let pennon = cx.sheet(
            &[
                head,
                [head[0], top - 0.075, head[2]],
                [
                    head[0] + 0.13 * a.cos(),
                    top - 0.025,
                    head[2] + 0.13 * a.sin(),
                ],
            ],
            [0.0, 0.0, 1.0],
        );
        add(m, budget, pennon, colour);
    }
    let king_pennon = cx.sheet(
        &[[0.5, 0.95, 0.5], [0.5, 0.88, 0.5], [0.66, 0.915, 0.46]],
        [0.0, 0.0, 1.0],
    );
    add(m, budget, king_pennon, swatch::GOLD);
    if has_walls {
        cx.doorway(
            m,
            budget,
            &[
                [0.44, 0.0, 0.863],
                [0.56, 0.0, 0.863],
                [0.56, 0.20, 0.863],
                [0.5, 0.26, 0.863],
                [0.44, 0.20, 0.863],
            ],
            [0.0, 0.0, 1.0],
            0.006,
        );
    }
    let tan = swatch::SAND.darker(0.10);
    let mut porch = Solid::default();
    porch.append(cx.sheet(
        &[
            [0.39, 0.28, 0.82],
            [0.5, 0.38, 0.82],
            [0.5, 0.34, 0.99],
            [0.39, 0.24, 0.99],
        ],
        [0.0, 1.0, 0.0],
    ));
    porch.append(cx.sheet(
        &[
            [0.5, 0.38, 0.82],
            [0.61, 0.28, 0.82],
            [0.61, 0.24, 0.99],
            [0.5, 0.34, 0.99],
        ],
        [0.0, 1.0, 0.0],
    ));
    porch.append(cx.sheet(
        &[[0.39, 0.24, 0.99], [0.61, 0.24, 0.99], [0.5, 0.12, 0.99]],
        [0.0, 0.0, 1.0],
    ));
    for side in [-1.0f32, 1.0] {
        porch.append(cx.sheet(
            &[
                [0.5 + 0.06 * side, 0.22, 0.86],
                [0.5 + 0.06 * side, 0.0, 0.86],
                [0.5 + 0.12 * side, 0.02, 0.93],
            ],
            [0.0, 0.0, 1.0],
        ));
    }
    add(m, budget, porch, tan);
    for x in [0.40f32, 0.60] {
        add(
            m,
            budget,
            cx.bar([x, 0.0, 0.98], [x, 0.24, 0.98], 0.005),
            swatch::WOOD,
        );
    }
}

/// The height share where the tipi's hide ends and its poles stand clear.
const TIPI_TOP: f32 = 0.84;

/// The `z` share of the tipi's axis at height `y`: it leans back, so the back is steeper.
fn tipi_axis(y: f32) -> f32 {
    0.5 - 0.105 * y / TIPI_TOP
}

/// The tipi's radius at height `y`, as a share of the half box.
fn tipi_radius(y: f32) -> f32 {
    1.0 - 0.88 * y / TIPI_TOP
}

/// The tipi's half depth at the floor as a share of the box's length: the ring's corners stop
/// short of its axis, so it is more than half.
const TIPI_DEPTH: f32 = 0.525;

/// The corner `i` of the tipi's ten-sided ring at height `y`; the face from corner 2 to 3 faces
/// `+z`.
fn tipi_corner(i: u8, y: f32) -> [f32; 3] {
    let a = (36.0 * f32::from(i)).to_radians();
    let r = tipi_radius(y);
    [
        0.5 + 0.5 * r * a.cos(),
        y,
        tipi_axis(y) + TIPI_DEPTH * r * a.sin(),
    ]
}

/// The `z` share just proud of the tipi's front face at height `y`.
fn tipi_front(y: f32) -> f32 {
    tipi_axis(y) + TIPI_DEPTH * tipi_radius(y) * 18.0f32.to_radians().cos() + 0.008
}

/// A hide cone with a zigzag belt and a dark cap, a pointed door, smoke flaps and crossed poles.
fn tipi(cx: Cx, budget: &mut Budget, m: &mut Model) {
    let hide = swatch::SAND;
    let (mut cone, mut belt, mut cap) = (Solid::default(), Solid::default(), Solid::default());
    for i in 0..10u8 {
        let mid = (18.0 + 36.0 * f32::from(i)).to_radians();
        let out = [mid.cos(), 0.6, mid.sin()];
        let edge = |y: f32| [tipi_corner(i, y), tipi_corner(i + 1, y)];
        for (lo, hi, into_cap) in [
            (0.0, 0.28, false),
            (0.42, 0.70, false),
            (0.70, TIPI_TOP, true),
        ] {
            let ([a0, a1], [b0, b1]) = (edge(lo), edge(hi));
            let panel = cx.face(&[a0, a1, b1, b0], out);
            if into_cap {
                cap.append(panel);
            } else {
                cone.append(panel);
            }
        }
        let ([a0, a1], [b0, b1]) = (edge(0.28), edge(0.42));
        let tooth = [
            f32::midpoint(b0[0], b1[0]),
            0.42,
            f32::midpoint(b0[2], b1[2]),
        ];
        belt.append(cx.face(&[a0, a1, tooth], out));
        cone.append(cx.face(&[a0, tooth, b0], out));
        cone.append(cx.face(&[a1, b1, tooth], out));
    }
    let has_cone = add(m, budget, cone, hide);
    add(m, budget, belt, swatch::BRICK);
    add(m, budget, cap, swatch::BRICK.darker(0.15));
    let door = [
        [0.39, 0.0, tipi_front(0.0)],
        [0.61, 0.0, tipi_front(0.0)],
        [0.5, 0.40, tipi_front(0.40)],
    ];
    if has_cone {
        cx.doorway(m, budget, &door, [0.0, 0.3, 1.0], 0.012);
    }
    let mut flaps = Solid::default();
    for side in [-1.0, 1.0] {
        flaps.append(cx.sheet(
            &[
                [0.5, 0.66, tipi_front(0.66)],
                [0.5, 0.80, tipi_front(0.80)],
                [0.5 + 0.19 * side, 0.91, tipi_front(0.80) + 0.053],
            ],
            [0.0, 0.3, 1.0],
        ));
    }
    add(m, budget, flaps, hide.darker(0.20));
    let top = tipi_axis(TIPI_TOP);
    for k in 0..6u8 {
        let a = (15.0 + 60.0 * f32::from(k)).to_radians();
        let foot = [0.5 - 0.06 * a.cos(), 0.76, top - 0.063 * a.sin()];
        let tip = [0.5 + 0.13 * a.cos(), 1.0, top + 0.137 * a.sin()];
        add(m, budget, cx.bar(foot, tip, 0.008), swatch::DARK_WOOD);
    }
}

impl Recipe for Tent {
    const NAME: &'static str = "tent";
    const FIT: FitMode = FitMode::Exact;
    const FLOOR: u32 = 200;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let Ok(b) = site.box3() else {
            return;
        };
        let cx = Cx { b };
        let mut budget = site.budget();
        match p.kind {
            Kind::Ridge if p.features.contains(&Feature::Camo) => {
                camo::build(
                    cx,
                    p.features.contains(&Feature::Guys),
                    site,
                    &mut budget,
                    m,
                );
            }
            Kind::Ridge => ridge(cx, p.features.contains(&Feature::Guys), &mut budget, m),
            Kind::Pavilion => pavilion(cx, p.stripes.unwrap_or(Stripes::RedWhite), &mut budget, m),
            Kind::BigTop => big_top(cx, &mut budget, m),
            Kind::Tipi => tipi(cx, &mut budget, m),
        }
        m.ground(GroundKind::Plain, |_| true);
    }

    fn check(p: &Params) -> Result<(), RecipeError> {
        if p.features.contains(&Feature::Guys) && p.kind != Kind::Ridge {
            return Err(RecipeError::invalid("guy lines are only for a ridge tent"));
        }
        if p.features.contains(&Feature::Camo) && p.kind != Kind::Ridge {
            return Err(RecipeError::invalid("camouflage is only for a ridge tent"));
        }
        if p.stripes.is_some() && p.kind != Kind::Pavilion {
            return Err(RecipeError::invalid("stripes are only for a pavilion"));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{CheckOpts, check_recipe, corners_in, recipe_case, row_mesh};

    /// The corners of the mesh of `text`, in a unit box, that carry `colour`.
    fn corners(text: &str, colour: Colour) -> Vec<[f32; 3]> {
        // The tests write rows as TOML lines; an inline table separates its keys with commas.
        let row = format!("{{ {} }}", text.replace('\n', ", "));
        corners_in(&row_mesh::<Tent>(&row, [1.0, 1.0, 1.0], 0, 2000), colour)
    }

    #[test]
    fn tents_fill_their_boxes_within_their_budgets() {
        let cases = [
            recipe_case("guyed-ridge", r#"{ kind = "ridge", features = ["guys"] }"#),
            recipe_case("plain-ridge", r#"{ kind = "ridge" }"#),
            recipe_case(
                "camo-ridge",
                r#"{ kind = "ridge", features = ["camo", "guys"] }"#,
            ),
            recipe_case(
                "pavilion",
                r#"{ kind = "pavilion", stripes = "red_white" }"#,
            ),
            recipe_case(
                "green-white-pavilion",
                r#"{ kind = "pavilion", stripes = "green_white" }"#,
            ),
            recipe_case(
                "green-tan-pavilion",
                r#"{ kind = "pavilion", stripes = "green_tan" }"#,
            ),
            recipe_case("big-top", r#"{ kind = "big_top" }"#),
            recipe_case("tipi", r#"{ kind = "tipi" }"#),
        ];
        check_recipe::<Tent>(
            &cases,
            &[
                (16, 8),
                (6, 0),
                (110, 0),
                (88, 0),
                (88, 0),
                (87, 0),
                (436, 0),
                (47, 0),
            ],
            CheckOpts {
                fit: Tent::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn each_tent_opens_on_plus_z() {
        for row in [
            r#"kind = "ridge""#,
            r#"kind = "pavilion""#,
            r#"kind = "big_top""#,
            r#"kind = "tipi""#,
        ] {
            let door = corners(row, swatch::BLACK);
            assert!(!door.is_empty(), "{row}");
            assert!(door.iter().all(|p| p[2] > 0.0), "{row}: {door:?}");
        }
    }

    #[test]
    fn stripes_pick_the_pavilion_cloths() {
        let row = "kind = \"pavilion\"\nstripes = \"green_tan\"";
        assert!(corners(row, swatch::RED).is_empty());
        assert!(!corners(row, swatch::GREEN).is_empty());
        assert!(!corners(r#"kind = "pavilion""#, swatch::RED).is_empty());
    }

    #[test]
    fn the_big_top_flies_pennons_and_pegs_its_guys_to_every_edge() {
        let row = r#"kind = "big_top""#;
        for colour in [swatch::RED, swatch::WHITE] {
            assert!(!corners(row, colour).is_empty(), "{colour:?}");
        }
        assert!(corners(row, swatch::GOLD).iter().any(|p| p[1] > 0.95));
        let ropes = corners(row, swatch::SAND);
        for axis in [0, 2] {
            assert!(ropes.iter().any(|p| p[axis] < -0.48), "axis {axis}");
            assert!(ropes.iter().any(|p| p[axis] > 0.48), "axis {axis}");
        }
    }

    #[test]
    fn extras_are_refused_off_their_kind() {
        for (kind, features, stripes) in [
            (Kind::Tipi, vec![Feature::Guys], None),
            (Kind::Ridge, Vec::new(), Some(Stripes::RedWhite)),
            (Kind::Tipi, vec![Feature::Camo], None),
        ] {
            let params = Params {
                kind,
                features,
                stripes,
            };
            assert!(Tent::check(&params).is_err(), "{params:?}");
        }
    }

    #[test]
    fn the_camo_tent_draws_every_piece_at_its_own_budget() {
        let row = r#"{ kind = "ridge", features = ["camo", "guys"] }"#;
        let tris = |budget| {
            row_mesh::<Tent>(row, [1.44, 1.2, 1.68], 0, budget)
                .triangles
                .len()
        };
        assert_eq!(tris(1100), tris(100_000));
    }
}
