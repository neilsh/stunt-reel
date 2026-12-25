//! The installation kinds' builders, in budget order.
//!
//! Every share is of the local box `b` (x across, y up, z tail to nose), built into the local
//! model the caller places by the row's heading frame.

use crate::parts::bands::{self, Patch};
use crate::prelude::*;
use crate::solid::{self, Caps, SideShading, Solid};
use crate::space::{BoxFace, FaceFrame};

use super::armour::{add, add_box, at, cut_ring, round_bar, share_rod, slab, tapered_box};
use super::ordnance::add_round;
use super::{Feature, Params, colours, has};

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
    if let Some(pad) = b.part([0.24, 0.0, 0.27], [0.76, 0.045, 0.73]) {
        add(m, budget, tapered(pad, 0.07), swatch::CONCRETE);
    }
    if let Some(column) = b.part([0.37, 0.045, 0.39], [0.63, 0.58, 0.61]) {
        add(m, budget, tapered(column, 0.18), paint.darker(0.45));
    }

    // An equipment cabinet on the pad, with a dark door.
    if let Some(cabinet) = b.part([0.64, 0.045, 0.30], [0.74, 0.13, 0.42]) {
        add(m, budget, Solid::box_(cabinet), paint.darker(0.15));
    }
    if let Some(door) = b.part([0.67, 0.045, 0.415], [0.71, 0.11, 0.425]) {
        add(m, budget, Solid::box_(door), swatch::BLACK.lighter(0.1));
    }

    // 3. The yoke: a turntable block and two arms reaching up behind the dish.
    let yoke = paint.darker(0.3);
    for (lo, hi) in [
        ([0.34, 0.56, 0.40], [0.66, 0.62, 0.60]),
        ([0.34, 0.62, 0.42], [0.41, 0.73, 0.52]),
        ([0.59, 0.62, 0.42], [0.66, 0.73, 0.52]),
    ] {
        if let Some(part) = b.part(lo, hi) {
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

/// The point `p` in the radar station's design metres (a 3.42 x 3.90 x 3.42 box, `x` and `z`
/// centred, `y` above the floor) carried into `b`.
fn station_point(b: Box3, p: [f32; 3]) -> [f32; 3] {
    b.point_at([(p[0] + 1.71) / 3.42, p[1] / 3.90, (p[2] + 1.71) / 3.42])
}

/// The box from design points `lo` to `hi` in [`station_point`]'s metres, inside `b`.
fn station_box(b: Box3, lo: [f32; 3], hi: [f32; 3]) -> Option<Box3> {
    b.part(
        [(lo[0] + 1.71) / 3.42, lo[1] / 3.90, (lo[2] + 1.71) / 3.42],
        [(hi[0] + 1.71) / 3.42, hi[1] / 3.90, (hi[2] + 1.71) / 3.42],
    )
}

/// Adds the design box from `lo` to `hi` to `m`, when `budget` can pay for it.
fn add_station_box(
    m: &mut Model,
    budget: &mut Budget,
    b: Box3,
    lo: [f32; 3],
    hi: [f32; 3],
    colour: Colour,
) {
    if let Some(part) = station_box(b, lo, hi) {
        add(m, budget, Solid::box_(part), colour);
    }
}

/// The radar station: a square equipment hut with a hip roof, whip aerials, a mast and yoke, and
/// a tilted dish with a blue feed spike, built in design metres inside `b`.
pub(super) fn radar_station(p: &Params, b: Box3, budget: &mut Budget, m: &mut Model) {
    let (paint, _) = colours(p);
    let mast = paint.darker(0.5);
    let s = b.width() / 3.42;
    // 1. The hut's walls, under a hip roof whose foot is buried in them so no two colours share
    // a plane.
    add_station_box(
        m,
        budget,
        b,
        [-1.67, 0.0, -1.67],
        [1.67, 0.55, 1.67],
        swatch::DESERT,
    );
    add(
        m,
        budget,
        solid::taper_box([0.5; 4], true).fit(
            station_point(b, [-1.63, 0.50, -1.63]),
            station_point(b, [1.63, 0.95, 1.63]),
        ),
        swatch::DARK_RED,
    );

    // The doorway on the +z wall, its dark leaf proud of a lighter frame.
    add_station_box(
        m,
        budget,
        b,
        [-0.34, 0.0, 1.60],
        [0.34, 0.50, 1.69],
        swatch::WALL,
    );
    add_station_box(
        m,
        budget,
        b,
        [-0.27, 0.02, 1.61],
        [0.27, 0.44, 1.705],
        swatch::BLACK.lighter(0.1),
    );
    // A dark window on the -z wall and red and gold panels on the side walls, each sunk into
    // its wall and standing proud of it.
    add_station_box(
        m,
        budget,
        b,
        [-0.45, 0.22, -1.70],
        [0.45, 0.48, -1.64],
        swatch::GLASS,
    );
    add_station_box(
        m,
        budget,
        b,
        [1.64, 0.22, -0.45],
        [1.70, 0.48, 0.45],
        swatch::RED,
    );
    add_station_box(
        m,
        budget,
        b,
        [-1.70, 0.22, -0.45],
        [-1.64, 0.48, 0.45],
        swatch::GOLD,
    );

    // 2. Four whip aerials near the roof corners, rooted inside the roof.
    for x in [-1.38f32, 1.38] {
        for z in [-1.38f32, 1.38] {
            add(
                m,
                budget,
                solid::rod(
                    station_point(b, [x, 0.40, z]),
                    station_point(b, [x, 1.50, z]),
                    0.01 * s,
                    4,
                ),
                swatch::CHROME,
            );
        }
    }

    // 3. The dish, tilted 35 degrees above the horizon toward +z, its highest rim vertex at
    // the box top: the face alternates white and light grey by sector, the back is darker.
    let (sin, cos) = 35.0f32.to_radians().sin_cos();
    let highest = 75.0f32.to_radians().sin() * cos + 0.28 * sin;
    let dish = Dish {
        centre: station_point(b, [0.0, 3.90 - 1.65 * highest, 0.0]),
        radius: 1.65 * s,
        axis: [0.0, sin, cos],
    };
    if let Some([face, back]) = dish.shell() {
        let mut segments: [Vec<solid::Face>; 2] = [Vec::new(), Vec::new()];
        for f in &face.faces {
            if f.v[0] % 2 == 0 {
                segments[0].push(*f);
            } else {
                segments[1].push(*f);
            }
        }
        for (segment, colour) in segments.into_iter().zip([swatch::WHITE, swatch::CHROME]) {
            add_round(
                m,
                budget,
                Solid {
                    verts: face.verts.clone(),
                    faces: segment,
                },
                colour,
            );
        }
        add_round(m, budget, back, swatch::GREY.darker(0.35));
    }

    // Ribs on the back of the dish, following its profile out from the centre.
    for k in 0..6u32 {
        let angle = std::f32::consts::TAU * (k as f32 + 0.5) / 6.0;
        let points = [
            dish.point(0.10, angle, -0.08),
            dish.point(0.50, angle, 0.0),
            dish.point(0.92, angle, 0.185),
        ];
        for (from, to) in points.iter().zip(points.iter().skip(1)) {
            add(m, budget, solid::rod(*from, *to, 0.02 * s, 3), mast);
        }
    }

    // 4. The mast: a tapered octagonal pedestal from inside the roof peak, a turntable block
    // and two arms reaching up behind the dish to struts on its back.
    // The whole head sits behind the dish, so none of it shows through the face.
    let ring = |y: f32, z: f32, r: f32| {
        (0..8u32)
            .map(|k| {
                let angle = std::f32::consts::TAU * k as f32 / 8.0 + std::f32::consts::FRAC_PI_8;
                let (sin_a, cos_a) = angle.sin_cos();
                station_point(b, [r * cos_a, y, z + r * sin_a])
            })
            .collect::<Vec<_>>()
    };
    if let Ok(pedestal) = Solid::loft(
        &[ring(0.80, 0.0, 0.30), ring(1.95, -0.35, 0.21)],
        Caps::Both,
        SideShading::Faceted,
    ) {
        add(m, budget, pedestal, mast);
    }
    add_station_box(
        m,
        budget,
        b,
        [-0.38, 1.90, -0.55],
        [0.38, 2.10, -0.15],
        mast,
    );
    for side in [-1.0f32, 1.0] {
        let (x0, x1) = if side < 0.0 {
            (-0.42, -0.30)
        } else {
            (0.30, 0.42)
        };
        add_station_box(m, budget, b, [x0, 2.00, -0.55], [x1, 2.42, -0.28], mast);
        let angle = if side < 0.0 {
            std::f32::consts::PI
        } else {
            0.0
        };
        add(
            m,
            budget,
            solid::rod(
                station_point(b, [0.36 * side, 2.30, -0.42]),
                dish.point(0.22, angle, -0.06),
                0.04 * s,
                6,
            ),
            mast,
        );
    }

    // 5. The feed: a blue spike along the dish axis to a point, held by three struts.
    let feed_ring = |r: f32, depth: f32| {
        (0..8u32)
            .map(|k| {
                let angle = std::f32::consts::TAU * k as f32 / 8.0 + std::f32::consts::FRAC_PI_8;
                dish.point(r, angle, depth)
            })
            .collect::<Vec<_>>()
    };
    if let Ok(feed) = Solid::loft(
        &[
            feed_ring(0.055, -0.03),
            feed_ring(0.035, 0.33),
            feed_ring(0.002, 1.10 / 1.65),
        ],
        Caps::Both,
        SideShading::Faceted,
    ) {
        add(m, budget, feed, swatch::DARK_BLUE);
    }
    for degrees in [90.0f32, 210.0, 330.0] {
        let angle = degrees.to_radians();
        add(
            m,
            budget,
            solid::rod(
                dish.point(0.85, angle, 0.20),
                dish.point(0.0, angle, 0.55),
                0.012 * s,
                4,
            ),
            // Its own dark, so it is told apart from the mast behind the dish.
            swatch::BLACK.lighter(0.1),
        );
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

/// The bunker: a sloped concrete casemate with dark firing slits, a porch and door at the nose,
/// sandbags beside it, a roof hatch and two aerials.
pub(super) fn bunker(p: &Params, b: Box3, budget: &mut Budget, m: &mut Model) {
    let (paint, _) = colours(p);
    let slit = swatch::BLACK.lighter(0.1);

    // 1. The casemate and its roof slab.
    if let Some(hull) = b.part([0.0, 0.0, 0.0], [1.0, 0.56, 0.82]) {
        add(m, budget, tapered(hull, 0.20), paint);
    }
    if let Some(roof) = b.part([0.19, 0.56, 0.15], [0.81, 0.62, 0.66]) {
        add(m, budget, tapered(roof, 0.06), paint.darker(0.2));
    }
    // 2. The porch and door at the nose.
    if let Some(porch) = b.part([0.28, 0.0, 0.66], [0.72, 0.40, 0.98]) {
        add(m, budget, tapered(porch, 0.06), paint.darker(0.1));
    }
    if let Some(door) = b.part([0.40, 0.0, 0.955], [0.60, 0.30, 1.0]) {
        add(m, budget, Solid::box_(door), swatch::ROOF_WOOD.darker(0.3));
    }
    // 3. Firing slits: one each side and one at the back, each under a lintel.
    for (lo, hi) in [
        ([0.04, 0.29, 0.30], [0.12, 0.37, 0.52]),
        ([0.88, 0.29, 0.30], [0.96, 0.37, 0.52]),
        ([0.40, 0.29, 0.04], [0.60, 0.37, 0.14]),
    ] {
        if let Some(opening) = b.part(lo, hi) {
            add(m, budget, Solid::box_(opening), slit);
        }
        if let Some(lintel) = b.part([lo[0], hi[1], lo[2]], [hi[0], hi[1] + 0.035, hi[2]]) {
            add(m, budget, Solid::box_(lintel), paint.lighter(0.12));
        }
    }
    // 4. A hatch on the roof.
    if let Some(hatch) = b.part([0.40, 0.62, 0.28], [0.60, 0.68, 0.46]) {
        add(m, budget, tapered(hatch, 0.12), paint.lighter(0.08));
    }
    // 5. Sandbags stacked either side of the porch.
    for (x0, x1) in [(0.08, 0.26), (0.74, 0.92)] {
        for (row, inset) in [(0.0, 0.0), (0.075, 0.025), (0.15, 0.05)] {
            if let Some(bag) = b.part([x0 + inset, row, 0.84], [x1 - inset, row + 0.075, 0.96]) {
                add(m, budget, tapered(bag, 0.12), swatch::DESERT.darker(0.35));
            }
        }
    }
    // 6. Two aerials, the taller at the back corner.
    for (x, z, top) in [(0.27, 0.22, 1.0), (0.70, 0.60, 0.84)] {
        let aerial = solid::rod(
            b.point_at([x, 0.56, z]),
            b.point_at([x, top, z]),
            0.008 * b.width(),
            4,
        );
        add(m, budget, aerial, slit);
    }
}

/// The ridge tent: leaning walls with side windows, a gabled roof whose ridge pole runs along the
/// length, an entrance awning on two poles at the nose, four guy lines and, for `medic`, a white
/// patch with a red cross on both roof slopes.
pub(super) fn tent(p: &Params, b: Box3, budget: &mut Budget, m: &mut Model) {
    let (canvas, _) = colours(p);
    let (rx, rz) = ([0.235, 0.765], [0.16, 0.78]);
    let (eave, apex) = (0.46, 1.0);
    if let Some(walls) = b.part([0.25, 0.0, 0.17], [0.75, eave + 0.02, 0.77]) {
        // The ends stay upright, so the door lies flat on the front one.
        add(
            m,
            budget,
            tent_taper(walls, [0.03, 0.03, 0.0, 0.0]),
            canvas.darker(0.2),
        );
    }
    let gable = |z: f32| vec![[rx[0], eave, z], [rx[1], eave, z], [0.5, apex - 0.02, z]];
    if let Some(roof) = slab(b, &[gable(rz[0]), gable(rz[1])]) {
        add(m, budget, roof, canvas);
    }
    // The ridge pole shows past both gables.
    add(
        m,
        budget,
        solid::rod(
            b.point_at([0.5, apex - 0.02, rz[0] - 0.03]),
            b.point_at([0.5, apex - 0.02, rz[1] + 0.03]),
            0.006 * b.width(),
            6,
        ),
        swatch::DARK_WOOD,
    );
    // The entrance awning, sloping down from the front gable to two poles.
    let awning = |y: f32, z: f32| {
        vec![
            [0.36, y, z],
            [0.64, y, z],
            [0.64, y + 0.035, z],
            [0.36, y + 0.035, z],
        ]
    };
    if let Some(sheet) = slab(b, &[awning(0.52, 0.77), awning(0.40, 0.94)]) {
        add(m, budget, sheet, canvas.lighter(0.12));
    }
    for x in [0.37, 0.63] {
        add(
            m,
            budget,
            solid::rod(
                b.point_at([x, 0.0, 0.93]),
                b.point_at([x, 0.43, 0.93]),
                0.005 * b.width(),
                4,
            ),
            swatch::DARK_WOOD,
        );
    }
    if has(p, Feature::Medic) {
        for side in [1.0, -1.0] {
            let edge = if side > 0.0 { rx[1] } else { rx[0] };
            let slope = |t: f32, z: f32| {
                [
                    edge + (0.5 - edge) * t + side * 0.006,
                    eave + (apex - 0.02 - eave) * t + 0.004,
                    z,
                ]
            };
            let (z0, z1) = if side > 0.0 {
                (0.54, 0.40)
            } else {
                (0.40, 0.54)
            };
            let o = b.point_at(slope(0.24, z0));
            let from = |p: [f32; 3]| [p[0] - o[0], p[1] - o[1], p[2] - o[2]];
            let face = FaceFrame {
                o,
                u: from(b.point_at(slope(0.24, z1))),
                v: from(b.point_at(slope(0.76, z0))),
            };
            m.try_add(
                budget,
                bands::paint(
                    &face,
                    // Full white blooms on a roof that faces the sun.
                    swatch::WHITE.darker(0.15),
                    &[
                        Patch::new([0.40, 0.12, 0.60, 0.88], swatch::RED),
                        Patch::new([0.12, 0.40, 0.88, 0.60], swatch::RED),
                    ],
                ),
            );
        }
    }
    // The open door: a dark gap on the front wall.
    if let Some(gap) = b.part([0.43, 0.0, 0.76], [0.57, 0.40, 0.772]) {
        add(
            m,
            budget,
            bands::rect_solid(&gap.face_frame(BoxFace::N)),
            swatch::BLACK,
        );
    }
    // Two rolled-up windows in each side wall.
    for x in [[0.249, 0.262], [0.738, 0.751]] {
        for z in [[0.27, 0.37], [0.55, 0.65]] {
            if let Some(pane) = b.part([x[0], 0.20, z[0]], [x[1], 0.32, z[1]]) {
                add_box(m, budget, pane, swatch::GLASS);
            }
        }
    }
    let radius = 0.0035 * b.width();
    for (sx, sz) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
        let from = [
            rx[0] + sx * (rx[1] - rx[0]),
            eave,
            rz[0] + sz * (rz[1] - rz[0]),
        ];
        add(
            m,
            budget,
            solid::rod(b.point_at(from), b.point_at([sx, 0.0, sz]), radius, 3),
            swatch::OCHRE,
        );
    }
}

/// [`solid::taper_box`] with `insets` carried into `b`.
fn tent_taper(b: Box3, insets: [f32; 4]) -> Solid {
    solid::taper_box(insets, true).fit_box(b)
}

/// A static gun mount: a mortar, or an empty launch rail raised toward the nose.
pub(super) fn gun_mount(p: &Params, site: &Site, b: Box3, budget: &mut Budget, m: &mut Model) {
    if has(p, Feature::Mortar) {
        mortar(p, b, budget, m);
    } else {
        static_launcher(p, site, b, budget, m);
    }
}

/// A mortar on a round base plate and bipod, ringed by a horseshoe of sandbags open at the rear,
/// with an ammunition box and three shells lying beside it.
fn mortar(p: &Params, b: Box3, budget: &mut Budget, m: &mut Model) {
    let (paint, _) = colours(p);
    let w = b.width();
    let plate = |y: f32| cut_ring([0.30, 0.08], [0.70, 0.36], y, 0.29, [0.0; 2]);
    if let Some(plate) = slab(b, &[plate(0.0), plate(0.07)]) {
        add(m, budget, plate, swatch::BLACK);
    }

    let tube_at = |t: f32| [0.5, 0.10 + 0.86 * t, 0.22 + 0.50 * t];
    let point = |t: f32| b.point_at(tube_at(t));
    add_round(
        m,
        budget,
        round_bar(point(0.0), point(1.0), 0.062 * w, 12),
        paint,
    );
    add_round(
        m,
        budget,
        round_bar(point(0.93), point(1.02), 0.074 * w, 12),
        swatch::BLACK,
    );
    add_round(
        m,
        budget,
        round_bar(point(0.58), point(0.68), 0.081 * w, 12),
        paint.darker(0.3),
    );
    for x in [0.30, 0.70] {
        add_round(
            m,
            budget,
            round_bar(point(0.63), b.point_at([x, 0.02, 0.74]), 0.021 * w, 6),
            paint.darker(0.3),
        );
    }
    // The sandbags: two courses round the front and sides, the upper one staggered.
    let spot = |deg: f32, y: f32| {
        let (sin, cos) = deg.to_radians().sin_cos();
        b.point_at([0.5 + 0.42 * sin, y, 0.52 + 0.42 * cos])
    };
    for (course, y, first, count) in [(0, 0.07, -122.0, 7), (1, 0.19, -104.0, 6)] {
        for k in 0..count {
            let from = first + 35.0 * k as f32;
            let tone = if (k + course) % 2 == 0 { 0.30 } else { 0.40 };
            add_round(
                m,
                budget,
                round_bar(spot(from, y), spot(from + 31.0, y), 0.065 * w, 6),
                swatch::DESERT.darker(tone),
            );
        }
    }
    tapered_box(
        m,
        budget,
        b,
        [[0.58, 0.0, 0.34], [0.76, 0.14, 0.50]],
        [0.08; 4],
        swatch::DARK_WOOD,
        true,
    );
    for z in [0.54, 0.60, 0.66] {
        add_round(
            m,
            budget,
            round_bar(
                b.point_at([0.62, 0.05, z]),
                b.point_at([0.76, 0.05, z]),
                0.026 * w,
                6,
            ),
            swatch::OCHRE,
        );
    }
}

/// An empty launch rail raised toward the nose on a four-footed wooden mount.
fn static_launcher(p: &Params, site: &Site, b: Box3, budget: &mut Budget, m: &mut Model) {
    let (paint, _) = colours(p);
    let dark = paint.darker(0.4);
    let pale = swatch::WHITE.darker(0.15);

    for (a, end) in [
        ([0.5, 0.03, 0.5], [0.5, 0.0, 0.0]),
        ([0.5, 0.03, 0.5], [0.5, 0.0, 1.0]),
        ([0.5, 0.03, 0.5], [0.0, 0.0, 0.5]),
        ([0.5, 0.03, 0.5], [1.0, 0.0, 0.5]),
    ] {
        let (a, end): ([f32; 3], [f32; 3]) = (a, end);
        let long = (end[0] - a[0]).abs() < 1e-6;
        let wide = if long { [0.10, 0.0] } else { [0.0, 0.07] };
        let slim = [wide[0] * 0.4, wide[1] * 0.4];
        let ring = |point: [f32; 3], w: [f32; 2], y0: f32, y1: f32| -> Vec<[f32; 3]> {
            [
                [point[0] - w[0], y0, point[2] - w[1]],
                [point[0] + w[0], y0, point[2] + w[1]],
                [point[0] + w[0], y1, point[2] + w[1]],
                [point[0] - w[0], y1, point[2] - w[1]],
            ]
            .into_iter()
            .map(|q| b.point_at(q))
            .collect()
        };
        if let Ok(foot) = Solid::loft(
            &[ring(a, slim, 0.0, 0.12), ring(end, wide, 0.0, 0.035)],
            Caps::Both,
            SideShading::Faceted,
        ) {
            add(m, budget, foot, swatch::DARK_WOOD);
        }
    }
    let pedestal = [
        cut_ring([0.38, 0.42], [0.62, 0.58], 0.05, 0.28, [0.0; 2]),
        cut_ring([0.38, 0.42], [0.62, 0.58], 0.22, 0.28, [0.15, 0.15]),
    ];
    if let Some(pedestal) = slab(b, &pedestal) {
        add(m, budget, pedestal, swatch::DARK_WOOD.lighter(0.1));
    }
    let base = [
        cut_ring([0.26, 0.26], [0.74, 0.74], 0.20, 0.22, [0.0; 2]),
        cut_ring([0.26, 0.26], [0.74, 0.74], 0.40, 0.22, [0.12, 0.06]),
    ];
    if let Some(base) = slab(b, &base) {
        add(m, budget, base, paint);
    }

    let point = |t: f32, x: f32, up: f32| [x, 0.40 + 0.52 * t + up, 0.24 + 0.54 * t];
    let bar = |t: [f32; 2], x: [f32; 2], up: [f32; 2]| -> Option<Solid> {
        let end = |t: f32| -> Vec<[f32; 3]> {
            [
                point(t, x[0], up[0]),
                point(t, x[1], up[0]),
                point(t, x[1], up[1]),
                point(t, x[0], up[1]),
            ]
            .to_vec()
        };
        slab(b, &[end(t[0]), end(t[1])])
    };
    let parts = [
        (bar([0.0, 1.0], [0.42, 0.58], [0.0, 0.03]), pale),
        (bar([0.0, 1.0], [0.40, 0.435], [-0.02, 0.075]), dark),
        (bar([0.0, 1.0], [0.565, 0.60], [-0.02, 0.075]), dark),
        (bar([0.0, 0.05], [0.40, 0.60], [0.02, 0.12]), dark),
        (bar([0.40, 0.45], [0.38, 0.62], [-0.05, -0.005]), dark),
    ];
    for (part, ink) in parts {
        if let Some(part) = part {
            add(m, budget, part, ink);
        }
    }
    for x in [0.36, 0.64] {
        let top = if x < 0.5 { 0.42 } else { 0.58 };
        share_rod(
            m,
            budget,
            site,
            b,
            [[x, 0.38, 0.66], point(0.66, top, -0.01)],
            0.0175 * b.width(),
            dark,
        );
    }
    share_rod(
        m,
        budget,
        site,
        b,
        [point(0.0, 0.34, 0.0), point(0.0, 0.66, 0.0)],
        0.032 * b.width(),
        dark,
    );
}
