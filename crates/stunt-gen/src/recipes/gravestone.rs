//! Gravestones (#2870): a flared-arm cross on a tapered pillar, a shield-shaped slab, a slant
//! marker with a plaque, a graveyard plot of small headstones and an open grave, all of our own
//! design.

use serde::Deserialize;

use crate::parts::mark::on_points;
use crate::prelude::*;
use crate::solid::{BallTier, Ends, SideShading, ball, taper_box};

/// The gravestone recipe.
#[derive(Clone, Copy, Debug)]
pub struct Gravestone;

/// Which gravestone a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A flared-arm cross on a tapered pillar and one sloped foot; ringed, a Celtic cross on an
    /// octagonal shaft and plinth.
    Cross,
    /// A shield-shaped or gothic-arch slab on a base, with a front inlay.
    Shield,
    /// A dark grey barrel-arched slant stone with side cheeks and a brass plaque.
    Slant,
    /// A small plot of assorted headstones about an open path.
    Graveyard,
    /// An open grave: a headstone, a pit and its slab pushed aside.
    OpenGrave,
}

/// An extra a gravestone row may add.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Feature {
    /// A ring behind the arms of a cross.
    Ring,
}

/// The variant of a shield slab.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Style {
    /// A curved-shoulder gothic-arch slab on a stepped curb base with bolsters and a ribbon bar.
    Arch,
}

/// The stone a cross or a shield is cut from.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Stone {
    /// Dark grey, or black on a shield.
    Dark,
    /// Pale rock on a cross, pale grey on a shield.
    Light,
}

/// What a gravestone row says.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which gravestone it is.
    pub kind: Kind,
    /// The extra features its kind draws.
    #[serde(default)]
    pub features: Vec<Feature>,
    /// The stone; a cross is light and a shield dark when not named.
    #[serde(default)]
    pub stone: Option<Stone>,
    /// A shield slab's variant; rejected on other kinds.
    #[serde(default)]
    pub style: Option<Style>,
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

    /// A tapered box over the shares `x`, `y`, `z`, with `[-x, +x, -z, +z]` top insets.
    fn taper(self, x: [f32; 2], y: [f32; 2], z: [f32; 2], insets: [f32; 4]) -> Option<Solid> {
        let span = Box3::from_min_max(self.p(x[0], y[0], z[0]), self.p(x[1], y[1], z[1])).ok()?;
        Some(taper_box(insets, true).fit_box(span))
    }

    /// The closed loft of the `(x, y)` outlines at their `z` shares, faceted.
    fn loft_xy(self, sections: &[(&[[f32; 2]], f32)]) -> Option<Solid> {
        let rings: Vec<Vec<[f32; 3]>> = sections
            .iter()
            .map(|&(outline, z)| outline.iter().map(|&[x, y]| self.p(x, y, z)).collect())
            .collect();
        Solid::loft(&rings, Caps::Both, SideShading::Faceted).ok()
    }

    /// Paints the convex ring through the shares `points` on the face within `reach` metres that
    /// faces `+z`.
    fn paint(
        self,
        m: &mut Model,
        budget: &mut Budget,
        points: &[[f32; 3]],
        reach: f32,
        colour: Colour,
    ) {
        let ring: Vec<[f32; 3]> = points.iter().map(|&[x, y, z]| self.p(x, y, z)).collect();
        on_points(&ring, [0.0, 0.0, 1.0], reach, colour).lay(m, budget);
    }
}

/// Adds `solid` in `colour` to `m` when `budget` can pay for it, and says whether it did.
fn add(m: &mut Model, budget: &mut Budget, solid: Option<Solid>, colour: Colour) -> bool {
    solid.is_some_and(|solid| m.try_add_solid(budget, solid, colour, Look::Flat))
}

/// The arms of a cross without a ring: shorter in the upright, on a taller pillar.
const SQUAT_CROSS: [[f32; 2]; 12] = [
    [0.35, 1.0],
    [0.65, 1.0],
    [0.57, 0.797],
    [0.92, 0.838],
    [0.92, 0.682],
    [0.57, 0.723],
    [0.67, 0.495],
    [0.33, 0.495],
    [0.43, 0.723],
    [0.08, 0.682],
    [0.08, 0.838],
    [0.43, 0.797],
];

/// The wider notched Celtic cross's outline, as `(x, y)` shares, for a ringed cross.
const CELTIC_CROSS: [[f32; 2]; 16] = [
    [0.34, 1.0],
    [0.66, 1.0],
    [0.62, 0.87],
    [0.58, 0.82],
    [0.78, 0.84],
    [0.97, 0.87],
    [0.97, 0.65],
    [0.78, 0.68],
    [0.58, 0.70],
    [0.66, 0.45],
    [0.34, 0.45],
    [0.42, 0.70],
    [0.22, 0.68],
    [0.03, 0.65],
    [0.03, 0.87],
    [0.22, 0.84],
];

/// An octagon ring inside `half` share of `x` and `z`, centred at `(0.5, y, 0.5)`.
fn oct_ring(cx: Cx, half: f32, y: f32) -> Vec<[f32; 3]> {
    let c = 0.414_213_57 * half;
    [
        [0.5 - c, 0.5 - half],
        [0.5 + c, 0.5 - half],
        [0.5 + half, 0.5 - c],
        [0.5 + half, 0.5 + c],
        [0.5 + c, 0.5 + half],
        [0.5 - c, 0.5 + half],
        [0.5 - half, 0.5 + c],
        [0.5 - half, 0.5 - c],
    ]
    .into_iter()
    .map(|[x, z]| cx.p(x, y, z))
    .collect()
}

/// A flared cross on a tapered pillar and a sloped foot; when `ring`, a Celtic cross with a ring
/// and boss on a collared octagonal shaft and plinth.
fn cross(cx: Cx, ring: bool, stone: Stone, budget: &mut Budget, m: &mut Model) {
    let (arms_colour, pillar_colour, foot_colour) = match (stone, ring) {
        (Stone::Light, true) => (
            swatch::ROCK.lighter(0.32),
            swatch::ROCK.darker(0.15),
            swatch::ROCK.darker(0.05),
        ),
        (Stone::Light, false) => (
            swatch::ROCK.lighter(0.25),
            swatch::ROCK.darker(0.15),
            swatch::ROCK.darker(0.15),
        ),
        (Stone::Dark, _) => (
            swatch::GREY.darker(0.30),
            swatch::GREY.darker(0.55),
            swatch::GREY.darker(0.30),
        ),
    };
    let outline: &[[f32; 2]] = if ring { &CELTIC_CROSS } else { &SQUAT_CROSS };
    let arms: Vec<[f32; 2]> = outline
        .iter()
        .map(|&[x, y]| {
            let p = cx.p(x, y, 0.0);
            [p[0], p[1]]
        })
        .collect();
    let solid = Profile::poly(&arms).ok().and_then(|profile| {
        let span = if ring {
            cx.p(0.0, 0.0, 0.40)[2]..cx.p(0.0, 0.0, 0.60)[2]
        } else {
            cx.p(0.0, 0.0, 0.39)[2]..cx.p(0.0, 0.0, 0.61)[2]
        };
        Solid::extrude(&profile, Axis::Z, span, Caps::Both).ok()
    });
    add(m, budget, solid, arms_colour);
    if ring {
        // Chamfered octagonal plinth reaching the full plan at `y = 0`.
        let plinth = Solid::loft(
            &[
                oct_ring(cx, 0.50, 0.0),
                oct_ring(cx, 0.50, 0.07),
                oct_ring(cx, 0.38, 0.14),
            ],
            Caps::Both,
            SideShading::Faceted,
        )
        .ok();
        add(m, budget, plinth, foot_colour);
        // Collared octagonal shaft: wider base collar, tapered body, necking collar below the arms.
        let shaft = Solid::loft(
            &[
                oct_ring(cx, 0.31, 0.13),
                oct_ring(cx, 0.31, 0.18),
                oct_ring(cx, 0.23, 0.19),
                oct_ring(cx, 0.18, 0.41),
                oct_ring(cx, 0.26, 0.43),
                oct_ring(cx, 0.26, 0.48),
            ],
            Caps::Both,
            SideShading::Faceted,
        )
        .ok();
        add(m, budget, shaft, pillar_colour);
        // Thick bevelled ring behind the wider Celtic cross arms and a raised centre boss.
        add(m, budget, Some(hoop(cx)), pillar_colour);
        let boss_pts = [
            [0.44f32, 0.72],
            [0.56, 0.72],
            [0.61, 0.76],
            [0.56, 0.80],
            [0.44, 0.80],
            [0.39, 0.76],
        ];
        add(
            m,
            budget,
            cx.loft_xy(&[(&boss_pts, 0.36), (&boss_pts, 0.64)]),
            pillar_colour,
        );
    } else {
        let pillar = cx.taper([0.22, 0.78], [0.14, 0.50], [0.22, 0.78], [0.12; 4]);
        add(m, budget, pillar, pillar_colour);
        let square = |inset: f32, y: f32| {
            vec![
                cx.p(inset, y, inset),
                cx.p(1.0 - inset, y, inset),
                cx.p(1.0 - inset, y, 1.0 - inset),
                cx.p(inset, y, 1.0 - inset),
            ]
        };
        let foot = Solid::loft(
            &[square(0.0, 0.0), square(0.0, 0.05), square(0.19, 0.14)],
            Caps::Both,
            SideShading::Faceted,
        )
        .ok();
        add(m, budget, foot, foot_colour);
    }
}

/// A thicker flat-sided ring of sixteen lengths round the crossing.
fn hoop(cx: Cx) -> Solid {
    const OUTER: f32 = 0.36;
    const INNER: f32 = 0.23;
    const Z: [f32; 2] = [0.43, 0.57];
    let [width, height, length] = cx.b.size();
    let aspect = width / height.max(1e-6);
    let mid = f32::midpoint(OUTER, INNER);
    let path: Vec<_> = (0..16)
        .map(|k| {
            let (sin, cos) = (std::f32::consts::TAU * (k as f32 + 0.5) / 16.0).sin_cos();
            (cx.p(0.5 + mid * cos, 0.76 + aspect * mid * sin, 0.5), 1.0)
        })
        .collect();
    let (a, c) = (0.5 * (OUTER - INNER) * width, 0.5 * (Z[1] - Z[0]) * length);
    let section = [[-a, -c], [a, -c], [a, c], [-a, c]];
    Solid::sweep(
        &section,
        &path,
        [0.0, 0.0, 1.0],
        Ends::Closed,
        SideShading::Faceted,
    )
    .unwrap_or_default()
}

/// The shield's outline, as `(x, y)` shares.
const SHIELD: [[f32; 2]; 5] = [
    [0.24, 0.18],
    [0.10, 0.70],
    [0.5, 1.0],
    [0.90, 0.70],
    [0.76, 0.18],
];

/// A shield-shaped slab with a bevelled face, a sloped base and a diamond inlay.
fn shield(cx: Cx, stone: Stone, budget: &mut Budget, m: &mut Model) {
    let (slab_colour, base_colour, diamond_colour) = match stone {
        Stone::Dark => (
            swatch::BLACK,
            swatch::GREY.darker(0.45),
            swatch::GREY.darker(0.15),
        ),
        Stone::Light => (
            swatch::GREY.darker(0.15),
            swatch::GREY.lighter(0.20),
            swatch::GREY.darker(0.45),
        ),
    };
    let bevel = SHIELD.map(|[x, y]| [0.5 + (x - 0.5) * 0.80, 0.60 + (y - 0.60) * 0.80]);
    let slab = cx.loft_xy(&[(&SHIELD, 0.30), (&SHIELD, 0.56), (&bevel, 0.72)]);
    let has_slab = add(m, budget, slab, slab_colour);
    let base = cx.taper(
        [0.0, 1.0],
        [0.0, 0.20],
        [0.0, 1.0],
        [0.13, 0.13, 0.20, 0.14],
    );
    add(m, budget, base, base_colour);
    let diamond = [
        [0.5, 0.74, 0.72],
        [0.60, 0.62, 0.72],
        [0.5, 0.50, 0.72],
        [0.40, 0.62, 0.72],
    ];
    if has_slab {
        cx.paint(m, budget, &diamond, 0.004, diamond_colour);
    }
}

/// The gothic-arch slab's curved-shoulder ogee outline, as `(x, y)` shares.
const OGEE_ARCH: [[f32; 2]; 11] = [
    [0.17, 0.15],
    [0.17, 0.50],
    [0.12, 0.62],
    [0.18, 0.74],
    [0.32, 0.85],
    [0.50, 1.00],
    [0.68, 0.85],
    [0.82, 0.74],
    [0.88, 0.62],
    [0.83, 0.50],
    [0.83, 0.15],
];

/// A curved-shoulder gothic-arch slab on a stepped overhanging curb base with side bolsters and
/// a horizontal ribbon bar inlay.
fn shield_arch(cx: Cx, stone: Stone, budget: &mut Budget, m: &mut Model) {
    let (slab_colour, base_colour, bolster_colour, bar_colour) = match stone {
        Stone::Dark => (
            swatch::BLACK,
            swatch::GREY.darker(0.45),
            swatch::GREY.darker(0.32),
            swatch::GREY.darker(0.15),
        ),
        Stone::Light => (
            swatch::GREY.darker(0.15),
            swatch::GREY.lighter(0.20),
            swatch::GREY.lighter(0.05),
            swatch::GREY.darker(0.45),
        ),
    };
    let bevel = OGEE_ARCH.map(|[x, y]| [0.5 + (x - 0.5) * 0.82, 0.56 + (y - 0.56) * 0.88]);
    let slab = cx.loft_xy(&[(&OGEE_ARCH, 0.28), (&OGEE_ARCH, 0.60), (&bevel, 0.72)]);
    let has_slab = add(m, budget, slab, slab_colour);
    // Overhanging curb base filling the full plan, then a narrower stepped sill.
    add(
        m,
        budget,
        cx.taper(
            [0.0, 1.0],
            [0.0, 0.09],
            [0.0, 1.0],
            [0.04, 0.04, 0.05, 0.05],
        ),
        base_colour,
    );
    add(
        m,
        budget,
        cx.taper(
            [0.07, 0.93],
            [0.08, 0.17],
            [0.14, 0.86],
            [0.05, 0.05, 0.08, 0.08],
        ),
        base_colour,
    );
    // Side bolsters flanking the slab feet.
    for x in [[0.03f32, 0.19], [0.81, 0.97]] {
        add(
            m,
            budget,
            cx.taper(x, [0.15, 0.30], [0.24, 0.76], [0.18, 0.18, 0.14, 0.14]),
            bolster_colour,
        );
    }
    // Horizontal ribbon bar across the front bevel face.
    let ribbon = [
        [0.24, 0.64, 0.72],
        [0.76, 0.64, 0.72],
        [0.76, 0.54, 0.72],
        [0.24, 0.54, 0.72],
    ];
    if has_slab {
        cx.paint(m, budget, &ribbon, 0.004, bar_colour);
    }
}

/// The barrel-arched slant stone's outline, as `(x, y)` shares.
const BARREL_SLANT: [[f32; 2]; 9] = [
    [0.07, 0.25],
    [0.93, 0.25],
    [0.93, 0.78],
    [0.84, 0.90],
    [0.68, 0.97],
    [0.50, 1.00],
    [0.32, 0.97],
    [0.16, 0.90],
    [0.07, 0.78],
];

/// The arched brass plaque's outline, as `(x, y)` shares.
const ARCH_PLAQUE: [[f32; 2]; 7] = [
    [0.14, 0.38],
    [0.86, 0.38],
    [0.86, 0.70],
    [0.71, 0.80],
    [0.50, 0.84],
    [0.29, 0.80],
    [0.14, 0.70],
];

/// The `z` share of the slant stone's leaning face at height share `y`.
fn slope(y: f32) -> f32 {
    0.90 - 0.62 * (y - 0.25) / 0.75
}

/// A dark grey barrel-arched wedge with chamfered side cheeks on a single splayed apron footing,
/// carrying a wider arched brass plaque on its leaning face.
fn slant(cx: Cx, budget: &mut Budget, m: &mut Model) {
    let stone = swatch::GREY.darker(0.50);
    let back: Vec<[f32; 3]> = BARREL_SLANT
        .iter()
        .map(|&[x, y]| cx.p(x, y, 0.08))
        .collect();
    let face: Vec<[f32; 3]> = BARREL_SLANT
        .iter()
        .map(|&[x, y]| cx.p(x, y, slope(y)))
        .collect();
    let wedge = Solid::loft(&[back, face], Caps::Both, SideShading::Faceted).ok();
    let has_wedge = add(m, budget, wedge, stone);
    // Low apron riser joining the wedge cleanly into the splayed footing.
    add(
        m,
        budget,
        cx.taper([0.07, 0.93], [0.12, 0.26], [0.08, 0.90], [0.0; 4]),
        stone,
    );
    // Chamfered side cheek buttresses along the lower wedge flanks.
    for x in [[0.03f32, 0.14], [0.86, 0.97]] {
        let cheek = cx.taper(x, [0.12, 0.56], [0.10, 0.88], [0.10, 0.10, 0.05, 0.45]);
        add(m, budget, cheek, swatch::GREY.darker(0.42));
    }
    // Single wide splayed apron footing filling the full plan at `y = 0`.
    let foot = cx.taper(
        [0.0, 1.0],
        [0.0, 0.14],
        [0.0, 1.0],
        [0.05, 0.05, 0.08, 0.08],
    );
    add(m, budget, foot, swatch::GREY.darker(0.40));
    // Arched-top framed brass plaque on the leaning face, no text.
    let on_face = |scale: f32| {
        ARCH_PLAQUE.map(|[x, y]| {
            let (x, y) = (0.5 + (x - 0.5) * scale, 0.58 + (y - 0.58) * scale);
            [x, y, slope(y)]
        })
    };
    if has_wedge {
        cx.paint(m, budget, &on_face(1.0), 0.004, swatch::WOOD.darker(0.20));
        cx.paint(m, budget, &on_face(0.84), 0.004, swatch::GOLD.darker(0.15));
    }
}

/// A headstone outline for the graveyard.
#[derive(Clone, Copy)]
enum Outline {
    Round,
    SquareShoulders,
    SquareCross,
}

/// The round-headed outline, as `(x, y)` shares of one slab.
const ROUND_HEAD: [[f32; 2]; 8] = [
    [0.0, 0.0],
    [1.0, 0.0],
    [1.0, 0.55],
    [0.85, 0.85],
    [0.65, 1.0],
    [0.35, 1.0],
    [0.15, 0.85],
    [0.0, 0.55],
];

/// The round-headed outline with squarer shoulders, as `(x, y)` shares of one slab.
const SQUARE_SHOULDERS: [[f32; 2]; 8] = [
    [0.0, 0.0],
    [1.0, 0.0],
    [1.0, 0.75],
    [0.78, 0.88],
    [0.62, 1.0],
    [0.38, 1.0],
    [0.22, 0.88],
    [0.0, 0.75],
];

/// The square-armed cross outline, as `(x, y)` shares of one slab.
const SQUARE_CROSS: [[f32; 2]; 12] = [
    [0.32, 1.0],
    [0.32, 0.82],
    [0.0, 0.82],
    [0.0, 0.62],
    [0.32, 0.62],
    [0.32, 0.0],
    [0.68, 0.0],
    [0.68, 0.62],
    [1.0, 0.62],
    [1.0, 0.82],
    [0.68, 0.82],
    [0.68, 1.0],
];

/// Ten small headstones about an open path, each a slab on a low wider foot.
///
/// Stones are tabled as `(outline, p, q, foot width, foot depth, slab width, top)`, where
/// `p = 1 - x` share (from `+x`) and `q` is the `z` share (from `-z`). Two stones sit below
/// the path (`q < 0.10`, `p < 0.6`) and eight stand above it (`q > 0.45`) in uneven rows.
/// The first three touch every side of the box between them (the full-height cross the `+x`
/// side, a low stone the `-z` side and the far corner stone the rest), so even a budget that
/// only pays for them still fills the box.
fn graveyard(cx: Cx, budget: &mut Budget, m: &mut Model) {
    // Weathered stone in three tones, the darkest near the slant stone's, so neighbours differ.
    let greys = [
        swatch::ROCK.darker(0.15),
        swatch::GREY.darker(0.30),
        swatch::GREY.darker(0.50),
    ];
    let stones: [(Outline, f32, f32, f32, f32, f32, f32); 10] = [
        (Outline::SquareCross, 0.1, 0.74, 0.21, 0.08, 0.2, 1.0),
        (Outline::Round, 0.18, 0.03, 0.23, 0.06, 0.17, 0.8),
        (Outline::SquareShoulders, 0.92, 0.965, 0.17, 0.07, 0.13, 0.9),
        (Outline::SquareShoulders, 0.45, 0.055, 0.2, 0.07, 0.15, 0.9),
        (Outline::Round, 0.36, 0.55, 0.2, 0.07, 0.15, 0.74),
        (Outline::SquareCross, 0.62, 0.6, 0.2, 0.07, 0.19, 0.96),
        (Outline::Round, 0.85, 0.72, 0.16, 0.06, 0.13, 0.9),
        (Outline::SquareShoulders, 0.3, 0.82, 0.21, 0.07, 0.17, 0.84),
        (Outline::SquareCross, 0.58, 0.88, 0.18, 0.06, 0.17, 0.92),
        (Outline::SquareShoulders, 0.18, 0.5, 0.2, 0.07, 0.15, 0.72),
    ];
    let (foot_h, slab_base) = (0.18, 0.06);
    let tones = greys.iter().copied().cycle();
    let pairs = tones.clone().zip(tones.skip(1));
    for (&(outline, p, q, foot_w, foot_d, slab_w, top), (slab_grey, foot_grey)) in
        stones.iter().zip(pairs)
    {
        let x = 1.0 - p;
        let foot = Box3::from_min_max(
            cx.p(x - foot_w / 2.0, 0.0, q - foot_d / 2.0),
            cx.p(x + foot_w / 2.0, foot_h, q + foot_d / 2.0),
        )
        .ok()
        .map(|span| taper_box([0.16, 0.16, 0.22, 0.22], false).fit_box(span));
        add(m, budget, foot, foot_grey);
        let local: &[[f32; 2]] = match outline {
            Outline::Round => &ROUND_HEAD,
            Outline::SquareShoulders => &SQUARE_SHOULDERS,
            Outline::SquareCross => &SQUARE_CROSS,
        };
        let slab: Vec<[f32; 2]> = local
            .iter()
            .map(|&[u, v]| {
                [
                    x - slab_w / 2.0 + u * slab_w,
                    slab_base + v * (top - slab_base),
                ]
            })
            .collect();
        let thick = foot_d * 0.62;
        let slab_solid = if matches!(outline, Outline::SquareCross) {
            let points: Vec<[f32; 2]> = slab
                .iter()
                .map(|&[sx, sy]| {
                    let pt = cx.p(sx, sy, 0.0);
                    [pt[0], pt[1]]
                })
                .collect();
            Profile::poly(&points).ok().and_then(|profile| {
                let span = cx.p(0.0, 0.0, q - thick / 2.0)[2]..cx.p(0.0, 0.0, q + thick / 2.0)[2];
                Solid::extrude(&profile, Axis::Z, span, Caps::Both).ok()
            })
        } else {
            // A bevelled face, shrunk about the slab's middle.
            let mid_y = slab_base + 0.5 * (top - slab_base);
            let face: Vec<[f32; 2]> = slab
                .iter()
                .map(|&[sx, sy]| [x + (sx - x) * 0.74, mid_y + (sy - mid_y) * 0.84])
                .collect();
            cx.loft_xy(&[
                (&*slab, q - thick / 2.0),
                (&*slab, q + thick / 6.0),
                (&*face, q + thick / 2.0),
            ])
        };
        add(m, budget, slab_solid, slab_grey);
    }
}

impl Recipe for Gravestone {
    const NAME: &'static str = "gravestone";
    const FIT: FitMode = FitMode::Exact;
    const FLOOR: u32 = 140;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let Ok(b) = site.box3() else {
            return;
        };
        let cx = Cx { b };
        let mut budget = site.budget();
        match p.kind {
            Kind::Cross => cross(
                cx,
                p.features.contains(&Feature::Ring),
                p.stone.unwrap_or(Stone::Light),
                &mut budget,
                m,
            ),
            Kind::Shield => match p.style {
                Some(Style::Arch) => {
                    shield_arch(cx, p.stone.unwrap_or(Stone::Dark), &mut budget, m);
                }
                None => shield(cx, p.stone.unwrap_or(Stone::Dark), &mut budget, m),
            },
            Kind::Slant => slant(cx, &mut budget, m),
            Kind::Graveyard => graveyard(cx, &mut budget, m),
            Kind::OpenGrave => open_grave(cx, &mut budget, m),
        }
        m.ground(GroundKind::Plain, |_| true);
    }

    fn check(p: &Params) -> Result<(), RecipeError> {
        if p.style.is_some() && p.kind != Kind::Shield {
            return Err(RecipeError::invalid("style is only for a shield slab"));
        }
        if p.kind == Kind::Graveyard && (!p.features.is_empty() || p.stone.is_some()) {
            return Err(RecipeError::invalid(
                "a graveyard takes no features or stone",
            ));
        }
        if p.kind == Kind::OpenGrave && (!p.features.is_empty() || p.stone.is_some()) {
            return Err(RecipeError::invalid(
                "an open grave takes no features or stone",
            ));
        }
        if p.features.contains(&Feature::Ring) && p.kind != Kind::Cross {
            return Err(RecipeError::invalid("a ring is only for a cross"));
        }
        if p.stone.is_some() && p.kind == Kind::Slant {
            return Err(RecipeError::invalid("a slant stone has one colour"));
        }
        Ok(())
    }
}

/// The pointed-arch outline of the open grave's headstone, as `(x, y)` shares.
const HEADSTONE: [[f32; 2]; 9] = [
    [0.20, 0.15],
    [0.80, 0.15],
    [0.80, 0.68],
    [0.74, 0.84],
    [0.62, 0.95],
    [0.50, 1.0],
    [0.38, 0.95],
    [0.26, 0.84],
    [0.20, 0.68],
];

/// One pit wall panel: four `(x, y, z)` share points.
type Quad3 = [[f32; 3]; 4];

/// An open grave: a grass plot with a sunk dark pit, its lid pushed askew across it, a dirt
/// mound beside the pit and a pointed headstone at the front (+z) end.
fn open_grave(cx: Cx, budget: &mut Budget, m: &mut Model) {
    // A closed box over the shares `x`, `y`, `z`.
    let bx = |x: [f32; 2], y: [f32; 2], z: [f32; 2]| {
        Box3::from_min_max(cx.p(x[0], y[0], z[0]), cx.p(x[1], y[1], z[1]))
            .ok()
            .map(Solid::box_)
    };
    let stone = swatch::GREY.darker(0.45);
    let pit = swatch::BLACK.darker(0.20);
    // The plot base first: it reaches the floor and all four sides, so it fills the box alone.
    add(
        m,
        budget,
        cx.taper(
            [0.0, 1.0],
            [0.0, 0.12],
            [0.0, 1.0],
            [0.04, 0.04, 0.03, 0.03],
        ),
        swatch::GRASS.darker(0.12),
    );
    // The headstone next, reaching the top of the box: a bevelled pointed arch at the +z end.
    let bevel: Vec<[f32; 2]> = HEADSTONE
        .iter()
        .map(|&[x, y]| [0.5 + (x - 0.5) * 0.84, 0.60 + (y - 0.60) * 0.90])
        .collect();
    add(
        m,
        budget,
        cx.loft_xy(&[(&HEADSTONE, 0.845), (&HEADSTONE, 0.925), (&*bevel, 0.965)]),
        stone,
    );
    // Its lighter raised face field, shrunk about the same middle.
    let field: Vec<[f32; 2]> = HEADSTONE
        .iter()
        .map(|&[x, y]| [0.5 + (x - 0.5) * 0.78, 0.60 + (y - 0.60) * 0.84])
        .collect();
    let has_field = add(
        m,
        budget,
        cx.loft_xy(&[(&*field, 0.95), (&*field, 0.985)]),
        swatch::GREY.lighter(0.15),
    );
    // A simple cross painted on that field.
    for ([x0, x1], [y0, y1]) in [([0.47, 0.53], [0.38, 0.82]), ([0.35, 0.65], [0.63, 0.71])] {
        let arm = [[x0, y0], [x1, y0], [x1, y1], [x0, y1]].map(|[x, y]| [x, y, 0.985]);
        if has_field {
            cx.paint(m, budget, &arm, 0.004, stone);
        }
    }
    // The headstone's wider plinth, sunk into the grass at the front end.
    add(
        m,
        budget,
        cx.taper(
            [0.12, 0.88],
            [0.10, 0.26],
            [0.80, 0.99],
            [0.10, 0.10, 0.08, 0.08],
        ),
        swatch::GREY.darker(0.30),
    );
    // The grass top, in four strips about the pit opening (8 cm thick over the base).
    for (x, z) in [
        ([0.0, 0.26], [0.0, 1.0]),
        ([0.68, 1.0], [0.0, 1.0]),
        ([0.26, 0.68], [0.0, 0.14]),
        ([0.26, 0.68], [0.80, 1.0]),
    ] {
        add(m, budget, bx(x, [0.10, 0.22], z), swatch::GRASS);
    }
    // The pit: a near-black floor sunk below the grass, with four sloped walls rising to it.
    add(m, budget, bx([0.31, 0.63], [0.07, 0.16], [0.20, 0.76]), pit);
    let panel = |a: &[[f32; 3]], b: &[[f32; 3]]| {
        let rings: Vec<Vec<[f32; 3]>> = [a, b]
            .iter()
            .map(|ring| ring.iter().map(|&[x, y, z]| cx.p(x, y, z)).collect())
            .collect();
        Solid::loft(&rings, Caps::Both, SideShading::Faceted).ok()
    };
    // Each wall's quad runs visible-top, visible-bottom, back-bottom, back-top.
    let walls: [(Quad3, Quad3); 4] = [
        (
            [
                [0.24, 0.23, 0.10],
                [0.34, 0.155, 0.10],
                [0.26, 0.10, 0.10],
                [0.18, 0.18, 0.10],
            ],
            [
                [0.24, 0.23, 0.84],
                [0.34, 0.155, 0.84],
                [0.26, 0.10, 0.84],
                [0.18, 0.18, 0.84],
            ],
        ),
        (
            [
                [0.70, 0.23, 0.10],
                [0.60, 0.155, 0.10],
                [0.68, 0.10, 0.10],
                [0.76, 0.18, 0.10],
            ],
            [
                [0.70, 0.23, 0.84],
                [0.60, 0.155, 0.84],
                [0.68, 0.10, 0.84],
                [0.76, 0.18, 0.84],
            ],
        ),
        (
            [
                [0.22, 0.23, 0.12],
                [0.22, 0.155, 0.22],
                [0.22, 0.10, 0.14],
                [0.22, 0.18, 0.06],
            ],
            [
                [0.72, 0.23, 0.12],
                [0.72, 0.155, 0.22],
                [0.72, 0.10, 0.14],
                [0.72, 0.18, 0.06],
            ],
        ),
        (
            [
                [0.22, 0.23, 0.82],
                [0.22, 0.155, 0.72],
                [0.22, 0.10, 0.80],
                [0.22, 0.18, 0.88],
            ],
            [
                [0.72, 0.23, 0.82],
                [0.72, 0.155, 0.72],
                [0.72, 0.10, 0.80],
                [0.72, 0.18, 0.88],
            ],
        ),
    ];
    for (a, b) in &walls {
        add(m, budget, panel(a, b), pit);
    }
    // The coffin lid pushed askew over the pit: a bevelled slab in plan-rotated shares (so it
    // stays in the box at any aspect), with a raised rim panel and a darker inset on top.
    let ring = |hx: f32, hz: f32, y: f32, scale: f32| {
        let (sin, cos) = 0.20f32.sin_cos();
        [(-hx, -hz), (hx, -hz), (hx, hz), (-hx, hz)]
            .iter()
            .map(|&(sx, sz)| {
                cx.p(
                    0.44 + (sx * cos + sz * sin) * scale,
                    y,
                    0.38 + (-sx * sin + sz * cos) * scale,
                )
            })
            .collect::<Vec<_>>()
    };
    let slab = |hx: f32, hz: f32, y0: f32, y1: f32| {
        Solid::loft(
            &[ring(hx, hz, y0, 1.0), ring(hx, hz, y1, 0.88)],
            Caps::Both,
            SideShading::Faceted,
        )
        .ok()
    };
    add(
        m,
        budget,
        slab(0.15, 0.27, 0.19, 0.31),
        swatch::GREY.darker(0.35),
    );
    add(
        m,
        budget,
        slab(0.105, 0.20, 0.295, 0.345),
        swatch::GREY.darker(0.20),
    );
    add(m, budget, slab(0.07, 0.145, 0.335, 0.37), stone);
    // A low faceted dirt mound beside the pit on the +x grass strip: pentagon sections along
    // `z`, widest and highest in the middle, their feet sunk into the grass.
    let mound_rings: Vec<Vec<[f32; 3]>> = [
        (0.28, 0.05, 0.24),
        (0.37, 0.10, 0.32),
        (0.47, 0.11, 0.35),
        (0.57, 0.10, 0.32),
        (0.65, 0.05, 0.24),
    ]
    .iter()
    .map(|&(z, half, top)| {
        [
            cx.p(0.84 - half, 0.16, z),
            cx.p(0.84 + half, 0.16, z),
            cx.p(0.84 + half * 0.55, top, z),
            cx.p(0.84, top + 0.02, z),
            cx.p(0.84 - half * 0.55, top, z),
        ]
        .to_vec()
    })
    .collect();
    add(
        m,
        budget,
        Solid::loft(&mound_rings, Caps::Both, SideShading::Faceted).ok(),
        swatch::DIRT.darker(0.38),
    );
    for (x, z, s) in [
        (0.10, 0.72, 0.05),
        (0.20, 0.24, 0.045),
        (0.84, 0.24, 0.04),
        (0.82, 0.72, 0.035),
    ] {
        let clod = ball(BallTier::Ring).fit(
            cx.p(x - s, 0.17, z - s * 1.6),
            cx.p(x + s, 0.17 + s * 0.8, z + s * 1.6),
        );
        m.try_add_solid(budget, clod, swatch::DIRT.darker(0.40), Look::Gouraud);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{CheckOpts, check_recipe, check_rows, corners_in, recipe_case, row_mesh};

    #[test]
    fn gravestones_fill_their_boxes_within_their_budgets() {
        let cases = [
            recipe_case("dark-cross", r#"{ kind = "cross", stone = "dark" }"#),
            recipe_case("shield", r#"{ kind = "shield" }"#),
            recipe_case("light-shield", r#"{ kind = "shield", stone = "light" }"#),
            recipe_case("slant", r#"{ kind = "slant" }"#),
            recipe_case("graveyard", r#"{ kind = "graveyard" }"#),
            recipe_case("open-grave", r#"{ kind = "open_grave" }"#),
        ];
        // The ring keeps its round in its row's own box only.
        check_rows::<Gravestone>(
            &[(
                recipe_case("ring-cross", r#"{ kind = "cross", features = ["ring"] }"#),
                &[([0.22, 0.52, 0.22], (164, 0))],
            )],
            CheckOpts {
                fit: Gravestone::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
        check_recipe::<Gravestone>(
            &cases,
            &[(164, 0), (62, 0), (58, 0), (2500, 1)],
            CheckOpts {
                fit: Gravestone::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn the_graveyard_leaves_its_path_open() {
        let params = Params {
            kind: Kind::Graveyard,
            features: Vec::new(),
            stone: None,
            style: None,
        };
        let site = Site {
            size: [1.56, 0.30, 2.03],
            seed: 0,
            budget: 1260,
        };
        let mut model = Model::new();
        Gravestone::build(&params, &site, &mut model);
        let mesh = model.finish_with(site.size, Gravestone::FIT);
        assert!(!mesh.triangles.is_empty());
        let (mut lo, mut hi) = ([f32::INFINITY; 3], [f32::NEG_INFINITY; 3]);
        for (corners, _) in &mesh.triangles {
            for corner in corners {
                for axis in 0..3 {
                    lo[axis] = lo[axis].min(corner[axis]);
                    hi[axis] = hi[axis].max(corner[axis]);
                }
            }
        }
        // Forbidden rectangles in (p, q): the path across the plot, and the strip below
        // it on the `p >= 0.6` side.
        let forbidden = [(0.0, 1.0, 0.10, 0.45), (0.6, 1.0, 0.0, 0.45)];
        for (index, (corners, _)) in mesh.triangles.iter().enumerate() {
            let share = |corner: &[f32; 3]| {
                (
                    1.0 - (corner[0] - lo[0]) / (hi[0] - lo[0]),
                    (corner[2] - lo[2]) / (hi[2] - lo[2]),
                )
            };
            let (mut p_lo, mut q_lo) = (f32::INFINITY, f32::INFINITY);
            let (mut p_hi, mut q_hi) = (f32::NEG_INFINITY, f32::NEG_INFINITY);
            for corner in corners {
                let (p, q) = share(corner);
                p_lo = p_lo.min(p);
                p_hi = p_hi.max(p);
                q_lo = q_lo.min(q);
                q_hi = q_hi.max(q);
            }
            for &(fp0, fp1, fq0, fq1) in &forbidden {
                assert!(
                    !(p_lo < fp1 && p_hi > fp0 && q_lo < fq1 && q_hi > fq0),
                    "triangle {index} bbox p {p_lo}..{p_hi} q {q_lo}..{q_hi} \
                     overlaps forbidden p {fp0}..{fp1} q {fq0}..{fq1}",
                );
            }
        }
    }

    /// The corners of the mesh of `text`, in a 1 by 2 by 1 box, that carry `colour`.
    fn corners(text: &str, colour: Colour) -> Vec<[f32; 3]> {
        // The tests write rows as TOML lines; an inline table separates its keys with commas.
        let row = format!("{{ {} }}", text.replace('\n', ", "));
        corners_in(
            &row_mesh::<Gravestone>(&row, [1.0, 2.0, 1.0], 0, 2000),
            colour,
        )
    }

    #[test]
    fn the_plaque_and_the_diamond_face_plus_z() {
        for (row, inlay) in [
            (r#"kind = "slant""#, swatch::GOLD.darker(0.15)),
            (r#"kind = "shield""#, swatch::GREY.darker(0.15)),
            (
                "kind = \"shield\"\nstyle = \"arch\"",
                swatch::GREY.darker(0.15),
            ),
        ] {
            let points = corners(row, inlay);
            assert!(!points.is_empty(), "{row}");
            for t in points.as_chunks::<3>().0 {
                let n = crate::solid::facet(*t);
                assert!(n[2] > 0.0, "{row}: {t:?}");
            }
        }
    }

    #[test]
    fn a_cross_spreads_its_arms_across_x() {
        let points = corners(r#"kind = "cross""#, swatch::ROCK.lighter(0.25));
        let widest = |axis: usize| points.iter().map(|p| p[axis].abs()).fold(0.0, f32::max);
        assert!(widest(0) > 2.0 * widest(2), "{points:?}");
    }

    #[test]
    fn a_ring_reaches_round_the_arms() {
        let rock = swatch::ROCK.darker(0.15);
        // Only the hoop reaches above the centre boss and the plain cross's pillar.
        let high = |row: &str| corners(row, rock).iter().any(|p| p[1] > 1.7);
        assert!(high("kind = \"cross\"\nfeatures = [\"ring\"]"));
        assert!(!high(r#"kind = "cross""#));
    }

    #[test]
    fn the_stone_picks_the_colours() {
        let dark_cross = "kind = \"cross\"\nstone = \"dark\"";
        let light_shield = "kind = \"shield\"\nstone = \"light\"";
        assert!(corners(dark_cross, swatch::ROCK.lighter(0.25)).is_empty());
        assert!(!corners(dark_cross, swatch::GREY.darker(0.55)).is_empty());
        assert!(corners(light_shield, swatch::BLACK).is_empty());
        assert!(!corners(light_shield, swatch::GREY.lighter(0.20)).is_empty());
        assert!(!corners(r#"kind = "shield""#, swatch::BLACK).is_empty());
    }

    #[test]
    fn a_ring_is_refused_off_a_cross() {
        let params = Params {
            kind: Kind::Shield,
            features: vec![Feature::Ring],
            stone: None,
            style: None,
        };
        assert!(Gravestone::check(&params).is_err());
    }

    #[test]
    fn style_is_refused_off_a_shield() {
        let params = Params {
            kind: Kind::Cross,
            features: Vec::new(),
            stone: None,
            style: Some(Style::Arch),
        };
        assert!(Gravestone::check(&params).is_err());
    }

    #[test]
    fn a_graveyard_takes_no_features_or_stone() {
        for params in [
            Params {
                kind: Kind::Graveyard,
                features: vec![Feature::Ring],
                stone: None,
                style: None,
            },
            Params {
                kind: Kind::Graveyard,
                features: Vec::new(),
                stone: Some(Stone::Dark),
                style: None,
            },
        ] {
            assert!(Gravestone::check(&params).is_err(), "{params:?}");
        }
    }

    #[test]
    fn the_open_grave_spends_no_more_at_a_wide_budget() {
        let size = [0.61, 0.36, 1.01];
        let at_budget = row_mesh::<Gravestone>(r#"{ kind = "open_grave" }"#, size, 0, 620);
        let wide = row_mesh::<Gravestone>(r#"{ kind = "open_grave" }"#, size, 0, 100_000);
        assert_eq!(at_budget.triangles.len(), wide.triangles.len());
        assert!(
            at_budget.triangles.len() <= 620,
            "{}",
            at_budget.triangles.len()
        );
    }

    #[test]
    fn a_slant_stone_takes_no_stone() {
        let params = Params {
            kind: Kind::Slant,
            features: Vec::new(),
            stone: Some(Stone::Light),
            style: None,
        };
        assert!(Gravestone::check(&params).is_err());
    }
}
