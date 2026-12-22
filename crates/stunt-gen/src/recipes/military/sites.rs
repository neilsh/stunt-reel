//! The installation kinds' builders, in budget order.
//!
//! Every share is of the local box `b` (x across, y up, z tail to nose), built into the local
//! model the caller places by the row's heading frame.

use crate::prelude::*;
use crate::solid::{self, Caps, SideShading, Solid};

use super::armour::{add, at, share_box};
use super::ordnance::add_round;
use super::{Params, colours};

/// The corners of the dish shell's rings.
const DISH_SIDES: usize = 12;

/// The dish shell's rings as (radius, depth) shares of the dish radius, from the middle of the
/// face out to the rim and back to the middle of the back.
///
/// The first [`FACE_RINGS`] are the face.
const DISH_PROFILE: [[f32; 2]; 6] = [
    [0.12, 0.0],
    [0.55, 0.09],
    [1.0, 0.28],
    [1.0, 0.23],
    [0.50, 0.01],
    [0.12, -0.07],
];

/// How many rings of [`DISH_PROFILE`] make the face.
const FACE_RINGS: usize = 3;

/// A tilted dish: the centre of its face, its radius and the unit axis it looks along, which
/// lies in the y-z plane, raised from +z.
#[derive(Clone, Copy)]
struct Dish {
    centre: [f32; 3],
    radius: f32,
    axis: [f32; 3],
}

impl Dish {
    /// The point `r` radii from the axis at `angle` (0 is +x, a quarter turn is up the face) and
    /// `depth` radii along the axis.
    fn point(self, r: f32, angle: f32, depth: f32) -> [f32; 3] {
        let [_, sin, cos] = self.axis;
        let (x, up) = (r * angle.cos(), r * angle.sin());
        [
            self.centre[0] + self.radius * x,
            self.centre[1] + self.radius * (up * cos + depth * sin),
            self.centre[2] + self.radius * (depth * cos - up * sin),
        ]
    }

    /// The closed shell, split into its face and its back.
    fn shell(self) -> Option<[Solid; 2]> {
        let step = std::f32::consts::TAU / DISH_SIDES as f32;
        let rings: Vec<Vec<_>> = DISH_PROFILE
            .iter()
            .map(|&[r, depth]| {
                (0..DISH_SIDES)
                    .map(|k| self.point(r, step * (k as f32 + 0.5), depth))
                    .collect()
            })
            .collect();
        let whole = Solid::loft(&rings, Caps::Both, SideShading::Smooth).ok()?;
        let face_corners = u32::try_from(FACE_RINGS * DISH_SIDES).ok()?;
        let (face, back): (Vec<_>, Vec<_>) = whole
            .faces
            .iter()
            .copied()
            .partition(|face| face.v.iter().all(|&v| v < face_corners));
        Some([face, back].map(|faces| Solid {
            verts: whole.verts.clone(),
            faces,
        }))
    }
}

/// The radar dish: a concrete pad with an equipment cabinet, a tapered pedestal, a yoke, a
/// tilted dish with its feed and four struts behind it.
pub(super) fn radar_dish(p: &Params, site: &Site, b: Box3, budget: &mut Budget, m: &mut Model) {
    let (paint, _) = colours(p);
    let facets = site.detail().facets;
    let [w, _, _] = b.size();
    let (sin, cos) = 40.0f32.to_radians().sin_cos();
    let dish = Dish {
        centre: b.point_at([0.5, 0.73, 0.52]),
        radius: 0.5 * w,
        axis: [0.0, sin, cos],
    };

    // 1-2. The pad and the pedestal.
    if let Some(pad) = share_box(b, [0.24, 0.0, 0.27], [0.76, 0.045, 0.73]) {
        add(m, budget, tapered(pad, 0.07), swatch::CONCRETE);
    }
    if let Some(column) = share_box(b, [0.37, 0.045, 0.39], [0.63, 0.58, 0.61]) {
        add(m, budget, tapered(column, 0.18), paint.darker(0.45));
    }

    // An equipment cabinet on the pad, with a dark door.
    if let Some(cabinet) = share_box(b, [0.64, 0.045, 0.30], [0.74, 0.13, 0.42]) {
        add(m, budget, Solid::box_(cabinet), paint.darker(0.15));
    }
    if let Some(door) = share_box(b, [0.67, 0.045, 0.415], [0.71, 0.11, 0.425]) {
        add(m, budget, Solid::box_(door), swatch::BLACK.lighter(0.1));
    }

    // 3. The yoke: a turntable block and two arms reaching up behind the dish.
    let yoke = paint.darker(0.3);
    for (lo, hi) in [
        ([0.34, 0.56, 0.40], [0.66, 0.62, 0.60]),
        ([0.34, 0.62, 0.42], [0.41, 0.73, 0.52]),
        ([0.59, 0.62, 0.42], [0.66, 0.73, 0.52]),
    ] {
        if let Some(part) = share_box(b, lo, hi) {
            add(m, budget, Solid::box_(part), yoke);
        }
    }

    // 4. The dish, its face lighter than its back.
    if let Some([face, back]) = dish.shell() {
        add_round(m, budget, face, paint.lighter(0.15));
        add_round(m, budget, back, paint);
    }

    // 5. The feed: a mast on the axis with a horn on its end.
    let feed = dish.point(0.0, 0.0, 0.58);
    add(
        m,
        budget,
        solid::rod(dish.point(0.0, 0.0, 0.0), feed, 0.022 * w, facets),
        swatch::BLACK.lighter(0.1),
    );
    add(
        m,
        budget,
        solid::rod(feed, dish.point(0.0, 0.0, 0.70), 0.055 * w, facets),
        swatch::BLACK.lighter(0.1),
    );

    // 6. Four struts from the yoke to the back of the dish.
    for (arm, angle) in [(0.63, 45.0f32), (0.37, 135.0), (0.37, 225.0), (0.63, 315.0)] {
        let from = b.point_at([arm, 0.66, 0.46]);
        let to = dish.point(0.72, angle.to_radians(), 0.12);
        add(m, budget, solid::rod(from, to, 0.012 * w, facets), yoke);
    }
}

/// The box `b` with its top pulled in by `inset` of its width and length on every side.
fn tapered(b: Box3, inset: f32) -> Solid {
    let lift = at(b, 1, 0.0);
    let [x, _, z] = b.min();
    solid::taper_box([inset; 4], true)
        .scale(b.size())
        .translate([x, lift, z])
}
