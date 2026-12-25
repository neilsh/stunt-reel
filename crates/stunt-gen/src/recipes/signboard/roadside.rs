//! The roadside board (#3449): a peak-topped board on two posts with our own marks.

use crate::prelude::*;
use crate::solid::{SideShading, taper_box};

use super::at;

/// The board faces' dark green.
const FACE_GREEN: Colour = Colour::rgb(0x2c, 0x5c, 0x46);

/// The board rim's outline in `(x, y)` shares: chamfered corners and a shallow peak between the
/// shoulders.
const RIM: [[f32; 2]; 11] = [
    [0.00, 0.50],
    [0.05, 0.42],
    [0.95, 0.42],
    [1.00, 0.50],
    [1.00, 0.83],
    [0.93, 0.90],
    [0.68, 0.90],
    [0.50, 1.00],
    [0.32, 0.90],
    [0.07, 0.90],
    [0.00, 0.83],
];

/// The coffee cup: a deep body, narrower at its foot.
const CUP: [[f32; 2]; 6] = [
    [0.145, 0.58],
    [0.225, 0.58],
    [0.250, 0.64],
    [0.255, 0.735],
    [0.115, 0.735],
    [0.120, 0.64],
];
/// The cup's cream lip.
const LIP: [[f32; 2]; 4] = [
    [0.105, 0.735],
    [0.265, 0.735],
    [0.265, 0.765],
    [0.105, 0.765],
];
/// The saucer under the cup, a shallow trapezoid.
const SAUCER: [[f32; 2]; 4] = [[0.11, 0.535], [0.26, 0.535], [0.31, 0.58], [0.06, 0.58]];
/// The cup handle: a C on the cup's right with the face showing through it.
const HANDLE: [[f32; 2]; 10] = [
    [0.250, 0.625],
    [0.295, 0.635],
    [0.320, 0.675],
    [0.305, 0.720],
    [0.253, 0.725],
    [0.253, 0.702],
    [0.287, 0.698],
    [0.295, 0.675],
    [0.284, 0.655],
    [0.250, 0.648],
];
/// The gold diamond in the peak.
const DIAMOND: [[f32; 2]; 4] = [[0.50, 0.86], [0.535, 0.905], [0.50, 0.95], [0.465, 0.905]];

/// The bar blade's deep purple faces.
const BAR_PURPLE: Colour = Colour::rgb(120, 90, 160);
/// The cocktail glass's and lime slice's white.
const BAR_GLASS: Colour = Colour::rgb(230, 235, 240);
/// The cherry and the straw's red.
const BAR_RED: Colour = Colour::rgb(195, 45, 55);
/// The hazard board's warm grey face.
const HAZARD_BOARD: Colour = Colour::rgb(105, 85, 85);
/// The hazard board's olive braces.
const HAZARD_OLIVE: Colour = Colour::rgb(108, 104, 60);
/// The hazard skull's and crossed bones' pale bone.
const HAZARD_BONE: Colour = Colour::rgb(238, 200, 170);

/// Builds the roadside board into `m`.
pub(super) fn build(bounds: Box3, budget: &mut Budget, m: &mut Model, style: super::Style) {
    match style {
        super::Style::Cafe => cafe(bounds, budget, m),
        super::Style::Bar => bar(bounds, budget, m),
        super::Style::Hazard => hazard(bounds, budget, m),
        _ => {}
    }
}

/// Builds the cafe roadside board into `m`.
fn cafe(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    // The posts first, so they stand even on a small budget.
    for x in [[0.12f32, 0.17], [0.83, 0.88]] {
        add_taper(
            bounds,
            budget,
            m,
            [x[0], 0.0, 0.28],
            [x[1], 0.50, 0.72],
            [0.15; 4],
            swatch::DARK_WOOD,
        );
    }
    add_board(bounds, budget, m);
    // The footings reach the front and back of the box.
    for x in [[0.08f32, 0.21], [0.79, 0.92]] {
        add_taper(
            bounds,
            budget,
            m,
            [x[0], 0.0, 0.0],
            [x[1], 0.07, 1.0],
            [0.2; 4],
            swatch::CONCRETE,
        );
    }
    // The marks on both faces; the back reads the same from behind, so it mirrors in `x`.
    add_face(bounds, budget, m, [0.80, 0.90], false);
    add_face(bounds, budget, m, [0.10, 0.20], true);
}

/// Adds a tapered box from `lo` to `hi` in box shares, in `colour`.
fn add_taper(
    bounds: Box3,
    budget: &mut Budget,
    m: &mut Model,
    lo: [f32; 3],
    hi: [f32; 3],
    insets: [f32; 4],
    colour: Colour,
) {
    if let Ok(b) = Box3::try_new(at(bounds, lo), at(bounds, hi)) {
        m.try_add_solid(
            budget,
            taper_box(insets, true).fit_box(b),
            colour,
            Look::Flat,
        );
    }
}

/// Adds the board: the cream rim with a green face stepped out of it on each side, as one loft
/// through the back face, the rim and the front face, painted cream on its sides and green on
/// its two caps.
fn add_board(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let face: Vec<[f32; 2]> = RIM
        .iter()
        .map(|&[x, y]| [0.5 + (x - 0.5) * 0.93, 0.66 + (y - 0.66) * 0.88])
        .collect();
    let ring = |outline: &[[f32; 2]], z: f32| -> Vec<[f32; 3]> {
        outline
            .iter()
            .map(|&[x, y]| bounds.point_at([x, y, z]))
            .collect()
    };
    let rings = [
        ring(&face, 0.18),
        ring(&RIM, 0.26),
        ring(&RIM, 0.74),
        ring(&face, 0.82),
    ];
    if let Ok(solid) = Solid::loft(&rings, Caps::Both, SideShading::Faceted) {
        // Three bands of eleven sides, two triangles a side, take the cream; the caps are green.
        let side_tris = 3 * RIM.len() * 2;
        let mut colours = vec![swatch::WALL.0; solid.faces.len()];
        for slot in colours.iter_mut().skip(side_tris) {
            *slot = FACE_GREEN.0;
        }
        let mut child = Model::new();
        child.add_painted(solid, colours, Look::Flat);
        m.try_add(budget, child);
    }
}

/// Adds the marks of one face at `z` shares, mirrored in `x` when `mirror`.
fn add_face(bounds: Box3, budget: &mut Budget, m: &mut Model, z: [f32; 2], mirror: bool) {
    for (outline, colour) in [
        (&CUP[..], swatch::GOLD),
        (&LIP[..], swatch::WALL),
        (&SAUCER[..], swatch::GOLD),
        (&HANDLE[..], swatch::GOLD),
    ] {
        add_plate(bounds, budget, m, &placed(outline, mirror), z, colour);
    }
    // The back's cup has no steam, so the whole board fits the row's budget.
    let wisps: &[f32] = if mirror { &[] } else { &[0.155, 0.215] };
    for &cx in wisps {
        // A curl of steam: up, over to the right and back again, about 0.018 wide.
        let wisp = [
            [cx - 0.009, 0.780],
            [cx + 0.009, 0.780],
            [cx + 0.027, 0.815],
            [cx + 0.011, 0.862],
            [cx - 0.007, 0.862],
            [cx + 0.009, 0.815],
        ];
        add_plate(bounds, budget, m, &placed(&wisp, mirror), z, swatch::WALL);
    }
    add_word_bar(
        bounds,
        budget,
        m,
        [0.40, 0.69, z[0]],
        [0.92, 0.79, z[1]],
        mirror,
        swatch::GOLD,
    );
    add_word_bar(
        bounds,
        budget,
        m,
        [0.44, 0.54, z[0]],
        [0.86, 0.62, z[1]],
        mirror,
        swatch::WALL,
    );
    add_plate(
        bounds,
        budget,
        m,
        &placed(&DIAMOND, mirror),
        z,
        swatch::GOLD,
    );
}

/// Adds a closed plate of `outline` from `z[0]` to `z[1]` in box shares, in `colour`.
fn add_plate(
    bounds: Box3,
    budget: &mut Budget,
    m: &mut Model,
    outline: &[[f32; 2]],
    z: [f32; 2],
    colour: Colour,
) {
    if let Some(solid) = Solid::plate(bounds, Axis::Z, outline, z) {
        m.try_add_solid(budget, solid, colour, Look::Flat);
    }
}

/// Adds a word bar from `lo` to `hi` in box shares, pointed at both ends (a hexagonal
/// silhouette), mirrored in `x` when `mirror`.
fn add_word_bar(
    bounds: Box3,
    budget: &mut Budget,
    m: &mut Model,
    lo: [f32; 3],
    hi: [f32; 3],
    mirror: bool,
    colour: Colour,
) {
    let (x, y, z) = ([lo[0], hi[0]], [lo[1], hi[1]], [lo[2], hi[2]]);
    let (x0, x1) = if mirror {
        (1.0 - x[1], 1.0 - x[0])
    } else {
        (x[0], x[1])
    };
    let cut = 0.04f32;
    let pt = |sx: f32, sy: f32, sz: f32| bounds.point_at([sx, sy, sz]);
    let pole = |sx: f32| vec![pt(sx, f32::midpoint(y[0], y[1]), f32::midpoint(z[0], z[1])); 4];
    let rect = |sx: f32| {
        vec![
            pt(sx, y[0], z[0]),
            pt(sx, y[0], z[1]),
            pt(sx, y[1], z[1]),
            pt(sx, y[1], z[0]),
        ]
    };
    let rings = [pole(x0), rect(x0 + cut), rect(x1 - cut), pole(x1)];
    if let Ok(solid) = Solid::loft(&rings, Caps::Both, SideShading::Faceted) {
        m.try_add_solid(budget, solid, colour, Look::Flat);
    }
}

/// `outline` mirrored in `x` when `mirror`, as it reads on the back face.
fn placed(outline: &[[f32; 2]], mirror: bool) -> Vec<[f32; 2]> {
    outline
        .iter()
        .map(|&[x, y]| [if mirror { 1.0 - x } else { x }, y])
        .collect()
}

/// Adds a closed flat-shaded box from `lo` to `hi` in box shares, in `colour`.
fn add_box_share(
    bounds: Box3,
    budget: &mut Budget,
    m: &mut Model,
    lo: [f32; 3],
    hi: [f32; 3],
    colour: Colour,
) {
    if let Ok(b) = Box3::try_new(at(bounds, lo), at(bounds, hi))
        && b.has_volume()
    {
        m.try_add_solid(budget, Solid::box_(b), colour, Look::Flat);
    }
}

/// A regular octagon outline about `centre`, with share radii `rx` and `ry`.
fn octagon(centre: [f32; 2], rx: f32, ry: f32) -> Vec<[f32; 2]> {
    (0..8)
        .map(|k| {
            let a = std::f32::consts::FRAC_PI_8 + k as f32 * std::f32::consts::FRAC_PI_4;
            let (sin, cos) = a.sin_cos();
            [centre[0] + rx * cos, centre[1] + ry * sin]
        })
        .collect()
}

/// An elliptical octagon ring in metres about the box's centre at share height `y`, with metres
/// radii `rx` and `rz`.
fn bowl_ring(bounds: Box3, centre: [f32; 3], y: f32, rx: f32, rz: f32) -> Vec<[f32; 3]> {
    let c = at(bounds, [centre[0], y, centre[2]]);
    (0..8)
        .map(|k| {
            let a = k as f32 * std::f32::consts::FRAC_PI_4;
            let (sin, cos) = a.sin_cos();
            [c[0] + rx * cos, c[1], c[2] + rz * sin]
        })
        .collect()
}

/// Builds the bar blade sign into `m`: footing and pole first so the spans stand on a small
/// budget, then the gold blade with its cocktail glass, the purple faces, and the marks on both
/// faces.
fn bar(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let size = bounds.size();
    // The tapered concrete footing, reaching the front and back of the box.
    add_taper(
        bounds,
        budget,
        m,
        [0.15, 0.0, 0.0],
        [0.85, 0.03, 1.0],
        [0.25; 4],
        swatch::CONCRETE,
    );
    // The centred grey pole, y 0..0.36.
    add_box_share(
        bounds,
        budget,
        m,
        [0.43, 0.0, 0.40],
        [0.57, 0.36, 0.60],
        swatch::CHROME,
    );
    // The gold blade, x 0..1, y 0.34..0.84, z 0.15..0.85: pointed at the bottom, clipped at the top.
    let gold: [[f32; 2]; 9] = [
        [0.0, 0.51],
        [0.08, 0.39],
        [0.5, 0.34],
        [0.92, 0.39],
        [1.0, 0.51],
        [1.0, 0.75],
        [0.92, 0.84],
        [0.08, 0.84],
        [0.0, 0.75],
    ];
    add_plate(bounds, budget, m, &gold, [0.15, 0.85], swatch::GOLD);
    // The cocktail glass on top, before the face marks so a small budget keeps it.
    let foot = [
        bowl_ring(
            bounds,
            [0.5, 0.0, 0.5],
            0.84,
            0.20 * size[0],
            0.28 * size[2],
        ),
        bowl_ring(
            bounds,
            [0.5, 0.0, 0.5],
            0.862,
            0.20 * size[0],
            0.28 * size[2],
        ),
    ];
    if let Ok(solid) = Solid::loft(&foot, Caps::Both, SideShading::Faceted) {
        m.try_add_solid(budget, solid, BAR_GLASS, Look::Flat);
    }
    m.try_add_solid(
        budget,
        crate::solid::rod(
            at(bounds, [0.5, 0.84, 0.5]),
            at(bounds, [0.5, 0.905, 0.5]),
            0.012,
            6,
        ),
        BAR_GLASS,
        Look::Flat,
    );
    // The cone bowl, apex down, its rim reaching x 0..1 at the top.
    let bowl = [
        bowl_ring(
            bounds,
            [0.5, 0.0, 0.5],
            0.89,
            0.07 * size[0],
            0.07 * size[2],
        ),
        bowl_ring(
            bounds,
            [0.5, 0.0, 0.5],
            0.935,
            0.28 * size[0],
            0.20 * size[2],
        ),
        bowl_ring(bounds, [0.5, 0.0, 0.5], 0.98, 0.5 * size[0], 0.35 * size[2]),
    ];
    if let Ok(solid) = Solid::loft(&bowl, Caps::Both, SideShading::Faceted) {
        m.try_add_solid(budget, solid, BAR_GLASS, Look::Flat);
    }
    // The straw: a slender square loft leaning out of the bowl, cut flat at y = 1.
    let straw_lo = at(bounds, [0.58, 0.90, 0.5]);
    let straw_hi = at(bounds, [0.78, 1.0, 0.5]);
    let straw_ring = |c: [f32; 3]| {
        vec![
            [c[0] - 0.009, c[1], c[2] - 0.009],
            [c[0] + 0.009, c[1], c[2] - 0.009],
            [c[0] + 0.009, c[1], c[2] + 0.009],
            [c[0] - 0.009, c[1], c[2] + 0.009],
        ]
    };
    if let Ok(solid) = Solid::loft(
        &[straw_ring(straw_lo), straw_ring(straw_hi)],
        Caps::Both,
        SideShading::Faceted,
    ) {
        m.try_add_solid(budget, solid, BAR_RED, Look::Flat);
    }
    // The cherry perched on the bowl's cap, a flattened ball.
    if let Ok(cherry_box) = Box3::try_new(
        at(bounds, [0.63, 0.962, 0.36]),
        at(bounds, [0.77, 0.99, 0.64]),
    ) {
        m.try_add_solid(
            budget,
            crate::solid::ball(BallTier::Ring).fit_box(cherry_box),
            BAR_RED,
            Look::Flat,
        );
    }
    // The purple faces, stepped proud of the gold blade on each side.
    let purple: [[f32; 2]; 5] = [
        [0.05, 0.52],
        [0.5, 0.38],
        [0.95, 0.52],
        [0.95, 0.80],
        [0.05, 0.80],
    ];
    add_plate(bounds, budget, m, &purple, [0.85, 0.88], BAR_PURPLE);
    add_plate(bounds, budget, m, &purple, [0.12, 0.15], BAR_PURPLE);
    // Our own marks on both faces: four gold bubbles climbing (radii in metres, so the share
    // radii run wider than tall on this tall narrow box), and a white lime slice.
    let bubbles: [([f32; 2], f32); 4] = [
        ([0.30, 0.50], 0.036),
        ([0.42, 0.60], 0.026),
        ([0.54, 0.69], 0.046),
        ([0.66, 0.765], 0.021),
    ];
    let lime: [[f32; 2]; 6] = [
        [0.60, 0.44],
        [0.66, 0.465],
        [0.74, 0.465],
        [0.80, 0.44],
        [0.74, 0.415],
        [0.66, 0.415],
    ];
    for z in [[0.88f32, 0.91], [0.09, 0.12]] {
        for (centre, r) in bubbles {
            let bubble = octagon(centre, r / size[0], r / size[1]);
            add_plate(bounds, budget, m, &bubble, z, swatch::GOLD);
        }
        add_plate(bounds, budget, m, &lime, z, BAR_GLASS);
    }
    // The purple and blue level faces are paint, not water.
    m.ground(GroundKind::Plain, |c| c == BAR_PURPLE.0);
}

/// A knob-ended bone outline from `a` to `b` in `(x, y)` shares: wide at each end, narrow in the
/// middle.
fn bone_outline(a: [f32; 2], b: [f32; 2]) -> Vec<[f32; 2]> {
    let d = [b[0] - a[0], b[1] - a[1]];
    let len = (d[0] * d[0] + d[1] * d[1]).sqrt();
    let dir = [d[0] / len, d[1] / len];
    let perp = [-dir[1], dir[0]];
    let stations: [(f32, f32); 6] = [
        (0.0, 0.040),
        (0.07, 0.052),
        (0.18, 0.026),
        (0.82, 0.026),
        (0.93, 0.052),
        (1.0, 0.040),
    ];
    let mut outline: Vec<[f32; 2]> = stations
        .iter()
        .map(|&(t, w)| [a[0] + d[0] * t + perp[0] * w, a[1] + d[1] * t + perp[1] * w])
        .collect();
    outline.extend(
        stations
            .iter()
            .rev()
            .map(|&(t, w)| [a[0] + d[0] * t - perp[0] * w, a[1] + d[1] * t - perp[1] * w]),
    );
    outline
}

/// The hazard skull's many-sided outline in `(x, y)` shares: a rounded cranium over a square jaw.
const SKULL: [[f32; 2]; 14] = [
    [0.40, 0.84],
    [0.46, 0.865],
    [0.54, 0.865],
    [0.60, 0.84],
    [0.66, 0.78],
    [0.685, 0.68],
    [0.67, 0.58],
    [0.62, 0.50],
    [0.605, 0.44],
    [0.395, 0.44],
    [0.38, 0.50],
    [0.33, 0.58],
    [0.315, 0.68],
    [0.34, 0.78],
];

/// Builds the hazard board into `m`: the board, its yellow frame and the rear braces first so the
/// spans stand on a small budget, then the skull, the crossed bones and the hazard band.
fn hazard(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    // The big warm grey board at the front, x 0..1, y 0..1, z 0.90..0.96.
    add_box_share(
        bounds,
        budget,
        m,
        [0.0, 0.0, 0.90],
        [1.0, 1.0, 0.96],
        HAZARD_BOARD,
    );
    // The thin yellow frame proud of the front face, reaching z 1.00.
    add_box_share(
        bounds,
        budget,
        m,
        [0.0, 0.0, 0.97],
        [0.045, 1.0, 1.0],
        swatch::YELLOW,
    );
    add_box_share(
        bounds,
        budget,
        m,
        [0.955, 0.0, 0.97],
        [1.0, 1.0, 1.0],
        swatch::YELLOW,
    );
    add_box_share(
        bounds,
        budget,
        m,
        [0.045, 0.955, 0.97],
        [0.955, 1.0, 1.0],
        swatch::YELLOW,
    );
    add_box_share(
        bounds,
        budget,
        m,
        [0.045, 0.0, 0.97],
        [0.955, 0.045, 1.0],
        swatch::YELLOW,
    );
    // Two olive triangular braces behind, reaching back to z = 0 on the ground. The plate outline
    // on `Axis::X` reads `[y, z]`.
    let brace: [[f32; 2]; 3] = [[0.0, 0.0], [0.0, 0.90], [0.70, 0.90]];
    for x in [[0.05f32, 0.11], [0.89, 0.95]] {
        if let Some(solid) = Solid::plate(bounds, Axis::X, &brace, x) {
            m.try_add_solid(budget, solid, HAZARD_OLIVE, Look::Flat);
        }
    }
    // The pale skull on the front face, proud of the board.
    add_plate(bounds, budget, m, &SKULL, [0.97, 0.985], HAZARD_BONE);
    // The black eye octagons, nose triangle and tooth slits, a step prouder still.
    for centre in [[0.425f32, 0.655], [0.575, 0.655]] {
        let eye = octagon(centre, 0.052, 0.065);
        add_plate(bounds, budget, m, &eye, [0.985, 0.995], swatch::BLACK);
    }
    let nose: [[f32; 2]; 3] = [[0.45, 0.575], [0.55, 0.575], [0.5, 0.50]];
    add_plate(bounds, budget, m, &nose, [0.985, 0.995], swatch::BLACK);
    for cx in [0.455f32, 0.5, 0.545] {
        add_plate(
            bounds,
            budget,
            m,
            &[
                [cx - 0.008, 0.445],
                [cx + 0.008, 0.445],
                [cx + 0.008, 0.49],
                [cx - 0.008, 0.49],
            ],
            [0.985, 0.995],
            swatch::BLACK,
        );
    }
    // The crossed bones under the skull, knobbed at both ends; one passes a step in front of the
    // other where they cross.
    add_plate(
        bounds,
        budget,
        m,
        &bone_outline([0.27, 0.23], [0.73, 0.41]),
        [0.97, 0.985],
        HAZARD_BONE,
    );
    add_plate(
        bounds,
        budget,
        m,
        &bone_outline([0.27, 0.41], [0.73, 0.23]),
        [0.985, 1.0],
        HAZARD_BONE,
    );
    // The hazard band along the bottom: slanted alternating yellow and black stripes.
    for i in 0..8usize {
        let x0 = 0.07 + i as f32 * 0.105;
        let x1 = x0 + 0.095;
        let slant = 0.04f32;
        let outline = [
            [x0, 0.07],
            [x1, 0.07],
            [x1 + slant, 0.19],
            [x0 + slant, 0.19],
        ];
        let colour = if i % 2 == 0 {
            swatch::BLACK
        } else {
            swatch::YELLOW
        };
        add_plate(bounds, budget, m, &outline, [0.97, 0.99], colour);
    }
}
