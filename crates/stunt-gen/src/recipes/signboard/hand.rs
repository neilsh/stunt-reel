//! The giant pointing hand (#3449).

use crate::prelude::*;
use crate::solid::{SideShading, rod};

/// The hand's skin.
const SKIN: Colour = Colour::rgb(0xd8, 0xa8, 0x78);
/// The forefingernail's pale pink.
const NAIL: Colour = Colour::rgb(0xf0, 0xd0, 0xc0);
/// The darker skin of the forefinger's crease bands.
const CREASE: Colour = Colour::rgb(0xa8, 0x78, 0x58);

/// `x` mirrored in the box when the hand points `-x`, itself otherwise.
fn mx(x: f32, mirror: bool) -> f32 {
    if mirror { 1.0 - x } else { x }
}

/// The closed tube lofted through `stations`, each `[x, y, half_height, half_depth, z_centre]`
/// in box shares, with `sides` corners a ring.
///
/// Centres and the path direction are worked in metres, so a ring square to the path at its
/// station is not sheared by the box's proportions.
fn tube(
    bounds: Box3,
    stations: &[[f32; 5]],
    sides: usize,
    mirror: bool,
    shading: SideShading,
) -> Option<Solid> {
    let centres: Vec<[f32; 3]> = stations
        .iter()
        .map(|&[x, y, _, _, z]| bounds.point_at([mx(x, mirror), y, z]))
        .collect();
    let last = centres.len().saturating_sub(1);
    let step = std::f32::consts::TAU / sides as f32;
    let mut rings = Vec::with_capacity(centres.len());
    for (i, &centre) in centres.iter().enumerate() {
        let &[_, _, half_h, half_d, _] = stations.get(i)?;
        let prev = centres.get(i.saturating_sub(1))?;
        let next = centres.get((i + 1).min(last))?;
        let [cx, cy, cz] = centre;
        let [px, py, _] = *prev;
        let [qx, qy, _] = *next;
        let (dx, dy) = (qx - px, qy - py);
        let len = dx.hypot(dy);
        if len <= 0.0 {
            return None;
        }
        let (nx, ny) = (-dy / len, dx / len);
        let (hh, hd) = (half_h * bounds.height(), half_d * bounds.length());
        rings.push(
            (0..sides)
                .map(|k| {
                    let (sin, cos) = (step * k as f32).sin_cos();
                    let along = cos * hh;
                    [cx + nx * along, cy + ny * along, cz + sin * hd]
                })
                .collect::<Vec<_>>(),
        );
    }
    Solid::loft(&rings, Caps::Both, shading).ok()
}

/// Adds the tube through `stations` in `colour` with `look`, when `budget` can pay for it.
#[expect(
    clippy::too_many_arguments,
    reason = "one argument per tube property each call site sets"
)]
fn add_tube(
    bounds: Box3,
    budget: &mut Budget,
    m: &mut Model,
    stations: &[[f32; 5]],
    sides: usize,
    mirror: bool,
    colour: Colour,
    look: Look,
    shading: SideShading,
) {
    if let Some(solid) = tube(bounds, stations, sides, mirror, shading) {
        m.try_add_solid(budget, solid, colour, look);
    }
}

/// Builds the hand into `m`, its fingers toward `front`.
///
/// The cuff stands at the `-front` end and the forefingertip at `front`; the sleeve's lower
/// edge and the lowest curled finger touch the bottom, the thumb's top the top, and the cuff
/// buttons the two depth faces.
pub(super) fn build(
    bounds: Box3,
    budget: &mut Budget,
    m: &mut Model,
    front: Side,
    style: super::Style,
) {
    let mirror = front == Side::W;
    match style {
        super::Style::Point => point(bounds, budget, m, mirror),
        super::Style::Thumb => thumb(bounds, budget, m, mirror),
        _ => {}
    }
}

/// One curled finger of the thumbs-up fist: a horizontal tube on the front of the palm at
/// centre height `y`, its tapered rounded end reaching `tip` on `x`.
fn curled_finger(bounds: Box3, budget: &mut Budget, m: &mut Model, y: f32, tip: f32, mirror: bool) {
    add_tube(
        bounds,
        budget,
        m,
        &[
            [0.42, y, 0.068, 0.25, 0.66],
            [tip - 0.16, y, 0.074, 0.27, 0.66],
            [tip - 0.06, y, 0.066, 0.23, 0.66],
            [tip, y, 0.024, 0.09, 0.66],
        ],
        8,
        mirror,
        SKIN,
        Look::Gouraud,
        SideShading::Smooth,
    );
}

/// Builds the thumbs-up fist into `m`.
///
/// The spanning pieces come first (sleeve at `x` 0, top finger at `x` 1, lowest finger at
/// `y` 0, thumb at `y` 1, cuff buttons at both `z` faces), then the cuff band, palm and the
/// middle fingers, so a small budget still keeps a fist reaching every side of the box.
fn thumb(bounds: Box3, budget: &mut Budget, m: &mut Model, mirror: bool) {
    // 1. Sleeve from `x` 0.00 to 0.18, its first ring standing on the box's cuff end.
    add_tube(
        bounds,
        budget,
        m,
        &[
            [0.0, 0.33, 0.29, 0.48, 0.5],
            [0.11, 0.33, 0.285, 0.47, 0.5],
            [0.18, 0.33, 0.27, 0.45, 0.5],
        ],
        10,
        mirror,
        swatch::DARK_BLUE,
        Look::Gouraud,
        SideShading::Smooth,
    );
    // 2. The topmost and lowest curled fingers first: they reach `x` 1 and `y` 0.
    curled_finger(bounds, budget, m, 0.503, 1.0, mirror);
    curled_finger(bounds, budget, m, 0.074, 0.90, mirror);
    // 3. The thumb rising from the palm to the top of the box.
    add_tube(
        bounds,
        budget,
        m,
        &[
            [0.40, 0.55, 0.12, 0.21, 0.60],
            [0.44, 0.74, 0.11, 0.20, 0.60],
            [0.48, 0.88, 0.10, 0.18, 0.60],
            [0.56, 0.955, 0.06, 0.11, 0.60],
        ],
        8,
        mirror,
        SKIN,
        Look::Gouraud,
        SideShading::Smooth,
    );
    // 4. Cuff buttons standing out of both depth faces to the box's depth sides.
    let bx = mx(0.21, mirror);
    for (z0, z1) in [(0.86f32, 1.0f32), (0.14, 0.0)] {
        m.try_add_solid(
            budget,
            rod(
                bounds.point_at([bx, 0.20, z0]),
                bounds.point_at([bx, 0.20, z1]),
                0.065,
                6,
            ),
            swatch::GOLD,
            Look::Flat,
        );
    }
    // 5. Shirt cuff band over the sleeve's wrist.
    add_tube(
        bounds,
        budget,
        m,
        &[[0.17, 0.33, 0.30, 0.50, 0.5], [0.25, 0.33, 0.30, 0.50, 0.5]],
        10,
        mirror,
        swatch::WHITE,
        Look::Flat,
        SideShading::Faceted,
    );
    // 6. The round palm/fist block behind the fingers.
    add_tube(
        bounds,
        budget,
        m,
        &[
            [0.22, 0.335, 0.20, 0.30, 0.5],
            [0.34, 0.335, 0.28, 0.38, 0.5],
            [0.48, 0.335, 0.285, 0.40, 0.5],
            [0.62, 0.335, 0.26, 0.38, 0.5],
            [0.74, 0.335, 0.18, 0.30, 0.5],
        ],
        10,
        mirror,
        SKIN,
        Look::Gouraud,
        SideShading::Smooth,
    );
    // 7. The two middle curled fingers, stacked between the top and lowest ones.
    curled_finger(bounds, budget, m, 0.360, 0.97, mirror);
    curled_finger(bounds, budget, m, 0.217, 0.94, mirror);
    // 8. The thumb's crease band, just proud of its surface.
    add_tube(
        bounds,
        budget,
        m,
        &[
            [0.442, 0.755, 0.121, 0.211, 0.60],
            [0.452, 0.785, 0.119, 0.208, 0.60],
        ],
        8,
        mirror,
        CREASE,
        Look::Gouraud,
        SideShading::Smooth,
    );
    // 9. Thumbnail plate standing proud of the thumb's front face near its tip.
    let (na, nb) = (mx(0.470, mirror), mx(0.565, mirror));
    let outline = [
        [na.min(nb), 0.835],
        [na.max(nb), 0.835],
        [na.max(nb), 0.925],
        [na.min(nb), 0.925],
    ];
    if let Some(solid) = Solid::plate(bounds, Axis::Z, &outline, [0.72, 0.80]) {
        m.try_add_solid(budget, solid, NAIL, Look::Flat);
    }
    // The sleeve's level blue faces are paint, not water.
    m.ground(GroundKind::Plain, |c| {
        c == swatch::BLUE.0 || c == swatch::DARK_BLUE.0
    });
}

/// Builds the pointing hand into `m`.
fn point(bounds: Box3, budget: &mut Budget, m: &mut Model, mirror: bool) {
    // 1. Sleeve, its first ring standing exactly on the cuff end of the box.
    add_tube(
        bounds,
        budget,
        m,
        &[[0.0, 0.45, 0.45, 0.48, 0.5], [0.20, 0.45, 0.40, 0.44, 0.5]],
        10,
        mirror,
        swatch::DARK_BLUE,
        Look::Gouraud,
        SideShading::Smooth,
    );
    // 2. Forefinger, its last ring standing exactly on the fingertip end of the box.
    add_tube(
        bounds,
        budget,
        m,
        &[
            [0.48, 0.70, 0.11, 0.17, 0.5],
            [0.66, 0.71, 0.095, 0.15, 0.5],
            [0.72, 0.72, 0.105, 0.16, 0.5],
            [0.80, 0.71, 0.09, 0.14, 0.5],
            [0.95, 0.70, 0.08, 0.13, 0.5],
            [1.00, 0.70, 0.03, 0.05, 0.5],
        ],
        8,
        mirror,
        SKIN,
        Look::Gouraud,
        SideShading::Smooth,
    );
    // The forefinger's crease bands at its two knuckles, just proud of its surface.
    for stations in [
        [
            [0.715, 0.719, 0.108, 0.163, 0.5],
            [0.735, 0.718, 0.102, 0.157, 0.5],
        ],
        [
            [0.795, 0.711, 0.093, 0.143, 0.5],
            [0.815, 0.710, 0.090, 0.140, 0.5],
        ],
    ] {
        add_tube(
            bounds,
            budget,
            m,
            &stations,
            8,
            mirror,
            CREASE,
            Look::Gouraud,
            SideShading::Smooth,
        );
    }
    // 3. Palm.
    add_tube(
        bounds,
        budget,
        m,
        &[
            [0.25, 0.43, 0.30, 0.30, 0.5],
            [0.34, 0.43, 0.34, 0.36, 0.5],
            [0.46, 0.43, 0.38, 0.38, 0.5],
            [0.56, 0.44, 0.34, 0.30, 0.5],
        ],
        10,
        mirror,
        SKIN,
        Look::Gouraud,
        SideShading::Smooth,
    );
    // 4. Shirt cuff band over the sleeve's wrist.
    add_tube(
        bounds,
        budget,
        m,
        &[[0.20, 0.45, 0.43, 0.47, 0.5], [0.27, 0.45, 0.43, 0.47, 0.5]],
        10,
        mirror,
        swatch::WHITE,
        Look::Flat,
        SideShading::Faceted,
    );
    // 5. Thumb, its crown ring raised a touch so the top touches the box top.
    add_tube(
        bounds,
        budget,
        m,
        &[
            [0.34, 0.66, 0.11, 0.20, 0.55],
            [0.40, 0.84, 0.09, 0.17, 0.55],
            [0.46, 0.927, 0.075, 0.14, 0.55],
            [0.54, 0.93, 0.035, 0.06, 0.55],
        ],
        8,
        mirror,
        SKIN,
        Look::Gouraud,
        SideShading::Smooth,
    );
    // 6. Three curled fingers; the lowest is lowered a touch so it touches the box bottom.
    for (y0, r) in [(0.52f32, 0.68f32), (0.34, 0.655), (0.162, 0.62)] {
        add_tube(
            bounds,
            budget,
            m,
            &[
                [0.50, y0, 0.085, 0.30, 0.55],
                [r - 0.04, y0, 0.085, 0.30, 0.55],
                [r, y0 - 0.03, 0.085, 0.28, 0.55],
                [r - 0.03, y0 - 0.08, 0.085, 0.24, 0.55],
                [0.54, y0 - 0.09, 0.05, 0.18, 0.55],
            ],
            8,
            mirror,
            SKIN,
            Look::Gouraud,
            SideShading::Smooth,
        );
    }
    // 7. Nail plate sunk into the top of the fingertip.
    let (na, nb) = (mx(0.89, mirror), mx(0.97, mirror));
    let outline = [
        [na.min(nb), 0.775],
        [na.max(nb), 0.775],
        [na.max(nb), 0.80],
        [na.min(nb), 0.80],
    ];
    if let Some(solid) = Solid::plate(bounds, Axis::Z, &outline, [0.42, 0.58]) {
        m.try_add_solid(budget, solid, NAIL, Look::Flat);
    }
    // 8. Cuff buttons standing out of both depth faces to the box's depth sides.
    let bx = mx(0.235, mirror);
    for (z0, z1) in [(0.84f32, 1.0f32), (0.16, 0.0)] {
        m.try_add_solid(
            budget,
            rod(
                bounds.point_at([bx, 0.30, z0]),
                bounds.point_at([bx, 0.30, z1]),
                0.09,
                6,
            ),
            swatch::GOLD,
            Look::Flat,
        );
    }
}
