//! The models of the landmark kinds.

use crate::parts::cable::strut;
use crate::parts::mark::{On, mark, rect};
use crate::prelude::*;
use crate::solid::{Caps, taper_box};

use super::{add, add_box, part};

/// The thin dry grass on top of Devils Tower: an olive khaki, since lighter yellow-greens snap to
/// sand or to the island's bright grass green.
const DRY_GRASS: Colour = Colour::hex(0x70_70_3c);

/// The bulldog's dark brown eye rings.
const MASK: Colour = swatch::ROOF_WOOD;

/// Adds a flat-topped taper box over the shares `lo`..`hi` of `b`, its top edges pulled in by
/// `insets` (`-x`, `+x`, `-z`, `+z`), when `budget` can pay.
pub(super) fn add_taper(
    m: &mut Model,
    budget: &mut Budget,
    b: Box3,
    lo: [f32; 3],
    hi: [f32; 3],
    insets: [f32; 4],
    colour: Colour,
) -> bool {
    part(b, lo, hi)
        .is_some_and(|piece| add(m, budget, taper_box(insets, true).fit_box(piece), colour))
}

/// Adds the silhouette `outline` (`[y, z]` shares of `b`, in order) extruded across the shares
/// `x` of the box width, when it is a simple polygon and `budget` can pay.
pub(super) fn add_side(
    m: &mut Model,
    budget: &mut Budget,
    b: Box3,
    outline: &[[f32; 2]],
    x: [f32; 2],
    colour: Colour,
) -> bool {
    Solid::plate(b, Axis::X, outline, x).is_some_and(|solid| add(m, budget, solid, colour))
}

/// Adds the front-facing polygon `outline` (`[x, y]` shares of `b`, in order) as a slab from
/// the `z` share `z[0]` to `z[1]`, when it is a simple polygon and `budget` can pay.
pub(super) fn add_front(
    m: &mut Model,
    budget: &mut Budget,
    b: Box3,
    outline: &[[f32; 2]],
    z: [f32; 2],
    colour: Colour,
) -> bool {
    Solid::plate(b, Axis::Z, outline, z)
        .is_some_and(|solid| m.try_add_solid(budget, solid, colour, Look::Flat))
}

/// The ring of an arched doorway `w` wide and `h` high, its foot's middle at `(x, y)`: a
/// rectangle under an arch that rises over the upper 0.45 of its height.
fn arch_ring(x: f32, y: f32, w: f32, h: f32) -> [[f32; 2]; 7] {
    let (half, spring) = (0.5 * w, 0.55 * h);
    let (c, s) = (std::f32::consts::FRAC_1_SQRT_2, h - spring);
    [
        [x - half, y],
        [x + half, y],
        [x + half, y + spring],
        [x + half * c, y + spring + s * c],
        [x, y + h],
        [x - half * c, y + spring + s * c],
        [x - half, y + spring],
    ]
}

/// The Bulldog Cafe in `b`, facing `+z`, after the replica at the Idle Hour café: a white bulldog
/// whose back rises into a wedge of a head (wide cranium, sloping brow, narrower jaw) with tall
/// pointed ears, square ringed eyes, a black nose over a white muzzle, a thin dark frowning mouth
/// line with drooping lip corners, a pipe held at the left of the mouth, thick front legs either
/// side of an arched green glazed doorway, and splayed paws with toes.
/// Spends `budget` in the order below, so the last pieces drop first.
pub(super) fn bulldog_cafe(b: Box3, budget: &mut Budget, m: &mut Model) {
    let coat = swatch::WHITE;
    add_side(
        m,
        budget,
        b,
        &[
            [0.00, 0.0],
            [0.00, 0.84],
            [0.67, 0.84],
            [0.649, 0.60],
            [0.485, 0.34],
            [0.381, 0.16],
            [0.196, 0.0],
        ],
        [0.176, 0.882],
        coat,
    );
    let chest = add_front(
        m,
        budget,
        b,
        &[
            [0.059, 0.00],
            [0.059, 0.278],
            [0.129, 0.485],
            [0.271, 0.608],
            [0.788, 0.608],
            [0.929, 0.485],
            [1.00, 0.278],
            [1.00, 0.00],
        ],
        [0.52, 0.84],
        coat,
    );
    add_front(
        m,
        budget,
        b,
        &[
            [0.319, 0.835],
            [0.741, 0.835],
            [0.882, 0.763],
            [0.882, 0.577],
            [0.741, 0.32],
            [0.647, 0.237],
            [0.412, 0.237],
            [0.319, 0.32],
            [0.176, 0.577],
            [0.176, 0.763],
        ],
        [0.54, 0.84],
        coat,
    );
    // The face: a wedge whose brow slopes forward into the snout.
    let face = add_side(
        m,
        budget,
        b,
        &[
            [0.835, 0.70],
            [0.835, 0.78],
            [0.773, 0.88],
            [0.732, 0.93],
            [0.381, 0.93],
            [0.258, 0.88],
            [0.237, 0.80],
            [0.278, 0.70],
        ],
        [0.247, 0.812],
        coat,
    );
    let muzzle = add_box(
        m,
        budget,
        b,
        [0.365, 0.299, 0.92],
        [0.694, 0.485, 0.975],
        coat.lighter(0.15),
    );
    if muzzle {
        // The thin mouth line with its drooping corners, painted across the muzzle and the face
        // behind it, one convex piece at a time.
        let mouth: [[f32; 2]; 16] = [
            [0.294, 0.361],
            [0.365, 0.412],
            [0.494, 0.433],
            [0.565, 0.433],
            [0.694, 0.412],
            [0.765, 0.361],
            [0.765, 0.258],
            [0.718, 0.258],
            [0.706, 0.34],
            [0.647, 0.387],
            [0.565, 0.402],
            [0.494, 0.402],
            [0.412, 0.387],
            [0.353, 0.34],
            [0.341, 0.258],
            [0.294, 0.258],
        ];
        // Each piece joins an edge of the upper line to the edge of the lower line facing it.
        for [p, q, r, s] in [
            [0, 1, 12, 13],
            [1, 2, 11, 12],
            [2, 3, 10, 11],
            [3, 4, 9, 10],
            [4, 5, 8, 9],
            [5, 6, 7, 8],
            [15, 0, 13, 14],
        ] {
            let ring = [p, q, r, s].map(|i| mouth.get(i).copied().unwrap_or_default());
            mark(b, On::Front(0.975), 0.14, &ring, swatch::GLASS).lay(m, budget);
        }
        let nose = [
            [0.424, 0.515],
            [0.635, 0.515],
            [0.588, 0.433],
            [0.471, 0.433],
        ];
        mark(b, On::Front(0.975), 0.05, &nose, swatch::BLACK).lay(m, budget);
    }
    if face {
        // The ringed square eyes and their glints.
        for (cx, glint) in [(0.365f32, 0.341), (0.694, 0.671)] {
            let nudge = 0.018 * (0.529 - cx).signum();
            for (half, colour) in [
                ([0.112, 0.088], MASK),
                ([0.073, 0.057], swatch::WHITE),
                ([0.04, 0.031], swatch::BLACK),
            ] {
                let dx = if colour == swatch::BLACK { nudge } else { 0.0 };
                let eye = rect(
                    [cx + dx - half[0], cx + dx + half[0]],
                    [0.619 - half[1], 0.619 + half[1]],
                );
                mark(b, On::Front(0.93), 0.004, &eye, colour).lay(m, budget);
            }
            let glint = rect([glint, glint + 0.053], [0.67, 0.706]);
            mark(b, On::Front(0.93), 0.004, &glint, swatch::WHITE).lay(m, budget);
        }
    }
    for flip in [-1.0f32, 1.0] {
        let x = |dx: f32| 0.529 + flip * dx;
        let ear = [[x(0.365), 0.753], [x(0.259), 1.00], [x(0.106), 0.753]];
        if add_front(m, budget, b, &ear, [0.64, 0.76], coat.darker(0.12)) {
            let inner = [[x(0.319), 0.773], [x(0.259), 0.959], [x(0.165), 0.773]];
            mark(b, On::Front(0.76), 0.004, &inner, swatch::BLACK).lay(m, budget);
        }
    }
    if chest {
        // The arched green door and its glazing, painted on the chest.
        for (foot, [w, h], colour) in [
            (0.0, [0.376, 0.32], swatch::GREEN),
            (0.021, [0.259, 0.247], swatch::GLASS),
        ] {
            mark(
                b,
                On::Front(0.84),
                0.004,
                &arch_ring(0.529, foot, w, h),
                colour,
            )
            .lay(m, budget);
        }
    }
    for (lo, hi) in [(0.106, 0.294), (0.765, 0.953)] {
        add_box(m, budget, b, [lo, 0.00, 0.76], [hi, 0.32, 0.86], coat);
        add_taper(
            m,
            budget,
            b,
            [lo - 0.024, 0.00, 0.86],
            [hi + 0.024, 0.103, 1.0],
            [0.12, 0.12, 0.0, 0.40],
            coat,
        );
    }
    add_taper(
        m,
        budget,
        b,
        [0.00, 0.608, 0.88],
        [0.165, 0.856, 1.0],
        [0.10, 0.10, 0.0, 0.0],
        swatch::WOOD,
    );
    let (from, to) = (
        b.point_at([0.082, 0.629, 0.95]),
        b.point_at([0.294, 0.485, 0.95]),
    );
    m.try_add(budget, strut(from, to, 0.047 * b.width(), swatch::WOOD));
    for x in [0.188f32, 0.294, 0.729, 0.835] {
        add_box(
            m,
            budget,
            b,
            [x, 0.098, 0.90],
            [x + 0.014, 0.108, 1.0],
            coat.darker(0.25),
        );
    }
}

/// Adds a fluted, tapering column over the shares `y` of the height of `b`: a `lobes`-toothed star
/// whose valleys sit at `depth` of its radius, scaled from the share `scale[0]` of the box's
/// half-extents at the bottom to `scale[1]` at the top, when `budget` can pay.
fn add_fluted(
    m: &mut Model,
    budget: &mut Budget,
    b: Box3,
    y: [f32; 2],
    scale: [f32; 2],
    (lobes, depth): (usize, f32),
    colour: Colour,
) {
    let [cx, _, cz] = b.point_at([0.5, 0.0, 0.5]);
    let (rx, rz) = (0.5 * b.width(), 0.5 * b.length());
    let points: Vec<[f32; 2]> = (0..2 * lobes)
        .map(|k| {
            let angle = std::f32::consts::PI * k as f32 / lobes as f32;
            let r = if k % 2 == 0 { 1.0 } else { depth };
            [cx + rx * r * angle.cos(), cz + rz * r * angle.sin()]
        })
        .collect();
    let (y0, y1) = (
        b.point_at([0.0, y[0], 0.0])[1],
        b.point_at([0.0, y[1], 0.0])[1],
    );
    if let Ok(profile) = Profile::poly(&points)
        && let Ok(solid) = Solid::extrude(&profile, Axis::Y, y0..y1, Caps::Both)
    {
        let tapered = solid.map(|[x, py, z]| {
            let t = (py - y0) / (y1 - y0);
            let k = scale[0] + (scale[1] - scale[0]) * t;
            [cx + (x - cx) * k, py, cz + (z - cz) * k]
        });
        add(m, budget, tapered, colour);
    }
}

/// Devils Tower in `b`: the Wyoming laccolith, a tapering mass of near-vertical fluted
/// columns standing on a pale skirt of fallen boulders ringed by dark pines, its flat top thinly
/// covered in dry yellow-green grass.
/// Spends `budget` in the order below, so the last pieces drop first.
pub(super) fn devils_tower(b: Box3, budget: &mut Budget, m: &mut Model) {
    add_fluted(
        m,
        budget,
        b,
        [0.0, 0.96],
        [0.88, 0.64],
        (16, 0.9),
        swatch::ROCK,
    );
    add_fluted(
        m,
        budget,
        b,
        [0.0, 0.30],
        [1.0, 0.70],
        (12, 0.97),
        swatch::ROCK.lighter(0.18),
    );
    add_fluted(
        m,
        budget,
        b,
        [0.96, 1.0],
        [0.62, 0.60],
        (16, 0.9),
        DRY_GRASS,
    );
    add_fluted(
        m,
        budget,
        b,
        [0.10, 0.80],
        [0.90, 0.69],
        (8, 0.93),
        swatch::ROCK.lighter(0.12),
    );
    // A low apron of dark pines round the foot.
    let [cx, y0, cz] = b.point_at([0.5, 0.0, 0.5]);
    let (rx, rz) = (0.46 * b.width(), 0.46 * b.length());
    for k in 0..12 {
        let angle = std::f32::consts::TAU * (k as f32 + 0.5) / 12.0;
        let pine = Solid::cone(0.045 * b.width(), 0.0, 0.14 * b.height(), 5);
        let at = [cx + rx * angle.cos(), y0, cz + rz * angle.sin()];
        add(m, budget, pine.translate(at), swatch::GRASS);
    }
    // The grass on the summit, not the pines.
    m.ground(GroundKind::Grass, |c| c == DRY_GRASS.0);
}

/// A moai in `b`, facing `+z`: one of the Easter Island statues, a tall head of volcanic tuff on a
/// torso block, with a heavy brow over deep eye sockets, a long straight nose, thin lips, a
/// jutting chin, long ears, slim arms bent to the belly and a red scoria topknot (pukao).
/// Spends `budget` in the order below, so the last pieces drop first.
pub(super) fn moai(b: Box3, budget: &mut Budget, m: &mut Model) {
    let tuff = swatch::ROCK;
    let head = add_side(
        m,
        budget,
        b,
        &[
            [0.40, 0.195],
            [0.92, 0.268],
            [0.92, 0.634],
            [0.86, 0.805],
            [0.78, 0.756],
            [0.60, 1.00],
            [0.55, 0.829],
            [0.50, 0.878],
            [0.47, 0.805],
            [0.42, 0.927],
            [0.40, 0.61],
        ],
        [0.109, 0.891],
        tuff,
    );
    add_taper(
        m,
        budget,
        b,
        [0.0, 0.0, 0.0],
        [1.0, 0.44, 0.927],
        [0.06, 0.06, 0.06, 0.06],
        tuff.darker(0.1),
    );
    if head {
        // The deep eye sockets under the brow, painted on the face.
        for cx in [0.283f32, 0.717] {
            let socket = rect([cx - 0.098, cx + 0.098], [0.745, 0.80]);
            mark(b, On::Front(0.805), 0.12, &socket, tuff.darker(0.45)).lay(m, budget);
        }
    }
    for (lo, hi) in [(0.033, 0.12), (0.88, 0.967)] {
        add_box(
            m,
            budget,
            b,
            [lo, 0.50, 0.341],
            [hi, 0.80, 0.488],
            tuff.darker(0.1),
        );
    }
    for (lo, hi) in [(0.065, 0.196), (0.804, 0.935)] {
        add_box(
            m,
            budget,
            b,
            [lo, 0.08, 0.866],
            [hi, 0.34, 0.951],
            tuff.lighter(0.1),
        );
    }
    add_box(
        m,
        budget,
        b,
        [0.283, 0.18, 0.902],
        [0.717, 0.25, 0.988],
        tuff.lighter(0.1),
    );
    // The red scoria topknot.
    add_box(
        m,
        budget,
        b,
        [0.174, 0.92, 0.22],
        [0.826, 1.0, 0.659],
        swatch::DARK_RED,
    );
}
