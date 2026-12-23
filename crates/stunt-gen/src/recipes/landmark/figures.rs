//! The models of the landmark kinds.

use crate::parts::cable::strut;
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
) {
    if let Some(piece) = part(b, lo, hi) {
        add(m, budget, taper_box(insets, true).fit_box(piece), colour);
    }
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
) {
    if let Some(solid) = side(b, outline, x) {
        add(m, budget, solid, colour);
    }
}

/// The closed solid [`add_side`] adds, or `None` when `outline` is not a simple polygon.
pub(super) fn side(b: Box3, outline: &[[f32; 2]], x: [f32; 2]) -> Option<Solid> {
    let points: Vec<[f32; 2]> = outline
        .iter()
        .map(|&[y, z]| {
            let p = b.point_at([0.0, y, z]);
            [p[1], p[2]]
        })
        .collect();
    let span = b.point_at([x[0], 0.0, 0.0])[0]..b.point_at([x[1], 0.0, 0.0])[0];
    let profile = Profile::poly(&points).ok()?;
    Solid::extrude(&profile, Axis::X, span, Caps::Both).ok()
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
) {
    let points: Vec<[f32; 2]> = outline
        .iter()
        .map(|&[x, y]| {
            let p = b.point_at([x, y, 0.0]);
            [p[0], p[1]]
        })
        .collect();
    let span = b.point_at([0.0, 0.0, z[0]])[2]..b.point_at([0.0, 0.0, z[1]])[2];
    if let Ok(profile) = Profile::poly(&points)
        && let Ok(solid) = Solid::extrude(&profile, Axis::Z, span, Caps::Both)
    {
        add(m, budget, solid, colour);
    }
}

/// Adds an arched slab `w` by `h` shares of the box width and height, standing at the share
/// `at` (`x`, `y`) of `b`, from the `z` share `z[0]` to `z[1]`, when `budget` can pay.
pub(super) fn add_arch(
    m: &mut Model,
    budget: &mut Budget,
    b: Box3,
    at: [f32; 2],
    size: [f32; 2],
    z: [f32; 2],
    colour: Colour,
) {
    let (w, h) = (size[0] * b.width(), size[1] * b.height());
    let foot = b.point_at([at[0], at[1], 0.0]);
    let span = b.point_at([0.0, 0.0, z[0]])[2]..b.point_at([0.0, 0.0, z[1]])[2];
    if let Ok(profile) = Profile::arch(w, h, 0.55 * h, 2)
        && let Ok(solid) = Solid::extrude(&profile, Axis::Z, span, Caps::Both)
    {
        add(m, budget, solid.translate([foot[0], foot[1], 0.0]), colour);
    }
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
            [0.03, 0.0],
            [0.03, 0.84],
            [0.68, 0.84],
            [0.66, 0.60],
            [0.50, 0.34],
            [0.40, 0.16],
            [0.22, 0.0],
        ],
        [0.20, 0.80],
        coat,
    );
    add_front(
        m,
        budget,
        b,
        &[
            [0.10, 0.03],
            [0.10, 0.30],
            [0.16, 0.50],
            [0.28, 0.62],
            [0.72, 0.62],
            [0.84, 0.50],
            [0.90, 0.30],
            [0.90, 0.03],
        ],
        [0.52, 0.84],
        coat,
    );
    add_front(
        m,
        budget,
        b,
        &[
            [0.32, 0.84],
            [0.68, 0.84],
            [0.80, 0.77],
            [0.80, 0.59],
            [0.68, 0.34],
            [0.60, 0.26],
            [0.40, 0.26],
            [0.32, 0.34],
            [0.20, 0.59],
            [0.20, 0.77],
        ],
        [0.54, 0.84],
        coat,
    );
    // The face: a wedge whose brow slopes forward into the snout.
    add_side(
        m,
        budget,
        b,
        &[
            [0.84, 0.70],
            [0.84, 0.78],
            [0.78, 0.88],
            [0.74, 0.93],
            [0.40, 0.93],
            [0.28, 0.88],
            [0.26, 0.80],
            [0.30, 0.70],
        ],
        [0.26, 0.74],
        coat,
    );
    add_box(
        m,
        budget,
        b,
        [0.36, 0.32, 0.92],
        [0.64, 0.50, 0.975],
        coat.lighter(0.15),
    );
    add_front(
        m,
        budget,
        b,
        &[
            [0.30, 0.38],
            [0.36, 0.43],
            [0.47, 0.45],
            [0.53, 0.45],
            [0.64, 0.43],
            [0.70, 0.38],
            [0.70, 0.28],
            [0.66, 0.28],
            [0.65, 0.36],
            [0.60, 0.405],
            [0.53, 0.42],
            [0.47, 0.42],
            [0.40, 0.405],
            [0.35, 0.36],
            [0.34, 0.28],
            [0.30, 0.28],
        ],
        [0.975, 0.985],
        swatch::GLASS,
    );
    add_front(
        m,
        budget,
        b,
        &[[0.41, 0.53], [0.59, 0.53], [0.55, 0.45], [0.45, 0.45]],
        [0.985, 0.997],
        swatch::BLACK,
    );
    for cx in [0.36f32, 0.64] {
        let nudge = 0.015 * (0.5 - cx).signum();
        for (half, z, colour) in [
            ([0.095, 0.085], [0.94, 0.952], MASK),
            ([0.062, 0.055], [0.952, 0.964], swatch::WHITE),
            ([0.034, 0.03], [0.964, 0.976], swatch::BLACK),
        ] {
            let dx = if colour == swatch::BLACK { nudge } else { 0.0 };
            add_box(
                m,
                budget,
                b,
                [cx + dx - half[0], 0.63 - half[1], z[0]],
                [cx + dx + half[0], 0.63 + half[1], z[1]],
                colour,
            );
        }
    }
    for flip in [-1.0f32, 1.0] {
        let x = |dx: f32| 0.5 + flip * dx;
        add_front(
            m,
            budget,
            b,
            &[[x(0.31), 0.76], [x(0.22), 1.0], [x(0.09), 0.76]],
            [0.64, 0.76],
            coat.darker(0.12),
        );
        add_front(
            m,
            budget,
            b,
            &[[x(0.27), 0.78], [x(0.22), 0.96], [x(0.14), 0.78]],
            [0.76, 0.78],
            swatch::BLACK,
        );
    }
    add_arch(
        m,
        budget,
        b,
        [0.5, 0.03],
        [0.32, 0.31],
        [0.84, 0.855],
        swatch::GREEN,
    );
    add_arch(
        m,
        budget,
        b,
        [0.5, 0.05],
        [0.22, 0.24],
        [0.855, 0.866],
        swatch::GLASS,
    );
    for (lo, hi) in [(0.14, 0.30), (0.70, 0.86)] {
        add_box(m, budget, b, [lo, 0.03, 0.76], [hi, 0.34, 0.86], coat);
        add_taper(
            m,
            budget,
            b,
            [lo - 0.02, 0.03, 0.86],
            [hi + 0.02, 0.13, 1.0],
            [0.12, 0.12, 0.0, 0.40],
            coat,
        );
    }
    add_taper(
        m,
        budget,
        b,
        [0.05, 0.62, 0.88],
        [0.19, 0.86, 1.0],
        [0.10, 0.10, 0.0, 0.0],
        swatch::WOOD,
    );
    let (from, to) = (
        b.point_at([0.12, 0.64, 0.95]),
        b.point_at([0.30, 0.50, 0.95]),
    );
    m.try_add(budget, strut(from, to, 0.04 * b.width(), swatch::WOOD));
    for x in [0.21f32, 0.30, 0.67, 0.76] {
        add_box(
            m,
            budget,
            b,
            [x, 0.125, 0.90],
            [x + 0.012, 0.135, 1.0],
            coat.darker(0.25),
        );
    }
    for cx in [0.34f32, 0.62] {
        add_box(
            m,
            budget,
            b,
            [cx, 0.68, 0.965],
            [cx + 0.045, 0.715, 0.98],
            swatch::WHITE,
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
    add_side(
        m,
        budget,
        b,
        &[
            [0.40, 0.28],
            [0.92, 0.34],
            [0.92, 0.64],
            [0.86, 0.78],
            [0.78, 0.74],
            [0.60, 0.94],
            [0.55, 0.80],
            [0.50, 0.84],
            [0.47, 0.78],
            [0.42, 0.88],
            [0.40, 0.62],
        ],
        [0.14, 0.86],
        tuff,
    );
    add_taper(
        m,
        budget,
        b,
        [0.04, 0.0, 0.12],
        [0.96, 0.44, 0.88],
        [0.06, 0.06, 0.06, 0.06],
        tuff.darker(0.1),
    );
    for cx in [0.30f32, 0.70] {
        add_box(
            m,
            budget,
            b,
            [cx - 0.09, 0.745, 0.70],
            [cx + 0.09, 0.80, 0.78],
            tuff.darker(0.45),
        );
    }
    for (lo, hi) in [(0.07, 0.15), (0.85, 0.93)] {
        add_box(
            m,
            budget,
            b,
            [lo, 0.50, 0.40],
            [hi, 0.80, 0.52],
            tuff.darker(0.1),
        );
    }
    for (lo, hi) in [(0.10, 0.22), (0.78, 0.90)] {
        add_box(
            m,
            budget,
            b,
            [lo, 0.08, 0.83],
            [hi, 0.34, 0.90],
            tuff.lighter(0.1),
        );
    }
    add_box(
        m,
        budget,
        b,
        [0.30, 0.18, 0.86],
        [0.70, 0.25, 0.93],
        tuff.lighter(0.1),
    );
    // The red scoria topknot.
    add_box(
        m,
        budget,
        b,
        [0.20, 0.92, 0.30],
        [0.80, 1.0, 0.66],
        swatch::DARK_RED,
    );
}
