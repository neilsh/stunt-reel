//! The military kinds' builders, in budget order.
//!
//! Every share is of the local box `b` (x across, y up, z tail to nose), built into the local
//! model the caller places by the row's heading frame.

use crate::parts::bands::{self, Patch};
use crate::parts::body::{self, Section};
use crate::parts::paint::Paint;
use crate::parts::wheel::{self, Wheel};
use crate::prelude::*;
use crate::solid::{self, taper_sides};

use super::{Feature, Panel, Params, camo_slabs, colours, has};

/// The sub-box of `b` between shares `lo` and `hi` (`[x, y, z]`), if it is a real box.
fn share_box(b: Box3, lo: [f32; 3], hi: [f32; 3]) -> Option<Box3> {
    Box3::try_new(b.point_at(lo), b.point_at(hi)).ok()
}

/// The tank flank colour: `Paint::Brown` snaps to maroon in the island palette, but a hull's
/// lower flank reads as orange-brown, so `Brown` takes this local likeness colour; every other
/// paint darkens a third.
fn flank(paint: Colour, brown: bool) -> Colour {
    if brown {
        Colour::rgb(142, 84, 32)
    } else {
        paint.darker(0.3)
    }
}

/// The unit-box `solid` (a [`solid::taper_sides`] side) carried into `b`.
///
/// `fit_box` would stretch each side's own bounds to `b`, which warps the sloped ones, so every
/// side of one taper box takes the same scale and shift instead.
fn in_box(solid: Solid, b: Box3) -> Solid {
    solid.scale(b.size()).translate(b.min())
}

/// Adds `solid` in `colour` to `m`, when `budget` can pay for it.
fn add(m: &mut Model, budget: &mut Budget, solid: Solid, colour: Colour) {
    let mut child = Model::new();
    child.add(solid, colour, Look::Flat);
    m.try_add(budget, child);
}

/// Adds the box `b` in `colour` to `m`, when `budget` can pay for it.
fn add_box(m: &mut Model, budget: &mut Budget, b: Box3, colour: Colour) {
    add(m, budget, Solid::box_(b), colour);
}

/// The metres of share `s` along `axis` (0 is x, 1 is y, anything else is z) of `b`.
fn at(b: Box3, axis: usize, s: f32) -> f32 {
    let point = match axis {
        0 => [s, 0.0, 0.0],
        1 => [0.0, s, 0.0],
        _ => [0.0, 0.0, s],
    };
    let [x, y, z] = b.point_at(point);
    match axis {
        0 => x,
        1 => y,
        _ => z,
    }
}

/// The humvee: a lofted body, a raked cabin, two axles, camouflage, a roof gun and a grille.
pub(super) fn humvee(p: &Params, site: &Site, b: Box3, budget: &mut Budget, m: &mut Model) {
    let (paint, _) = colours(p);
    // 1. The body, lofted through three hexagon sections (at, y0, belt, y1, bottom, shoulder, top).
    // Angular: a chamfered tail, tumblehome sides, a hood sloping to a raked nose.
    let section = |at, y0, belt, y1, bottom, shoulder, top| Section {
        at,
        y0,
        belt,
        y1,
        bottom,
        shoulder,
        top,
    };
    let sections = [
        section(0.0, 0.26, 0.46, 0.58, 0.88, 0.98, 0.80),
        section(0.10, 0.22, 0.50, 0.60, 0.96, 1.0, 0.84),
        section(0.58, 0.22, 0.50, 0.60, 0.96, 1.0, 0.84),
        section(0.80, 0.22, 0.50, 0.57, 0.96, 1.0, 0.86),
        section(0.93, 0.26, 0.46, 0.52, 0.90, 0.96, 0.82),
        section(1.0, 0.32, 0.44, 0.48, 0.76, 0.84, 0.68),
    ];
    m.try_add(budget, body::body(b, &sections, paint));

    // 2. The cabin: taper sides all round except the raked +z screen, which bands paint.
    if let Some(cabin) = share_box(b, [0.06, 0.56, 0.28], [0.94, 0.84, 0.74]) {
        let sides = taper_sides([0.10, 0.10, 0.14, 0.22], true);
        for (index, side) in sides.iter().enumerate() {
            if index != 3 {
                add(m, budget, in_box(side.clone(), cabin), paint);
            }
        }
        let [x0, y0, z1] = cabin.min();
        let [w, h, l] = cabin.size();
        let screen = FaceFrame {
            o: [x0, y0, z1],
            u: [w, 0.0, 0.0],
            v: [0.0, h, -0.22 * l],
        };
        m.try_add(
            budget,
            bands::paint(
                &screen,
                paint,
                &[Patch::new([0.12, 0.25, 0.88, 0.88], swatch::BLUE)],
            ),
        );
        // Side windows: small proud glass boxes on the cabin's slanted sides, in a blue-grey rather
        // than the screen's blue, since a level blue face (the boxes' tops) draws as water.
        for glass in [
            share_box(b, [0.88, 0.62, 0.34], [0.905, 0.78, 0.66]),
            share_box(b, [0.095, 0.62, 0.34], [0.12, 0.78, 0.66]),
        ]
        .into_iter()
        .flatten()
        {
            add_box(m, budget, glass, swatch::ROCK);
        }
    }

    // 3. The wheels: as tall as the body bottom, so the lowest rim corner stands on y = 0.
    let wheel = Wheel::for_detail(0.21 * b.height(), 0.17 * b.width(), 0.5, site.detail());
    for z in [0.18, 0.80] {
        m.try_add(
            budget,
            wheel::axle(b, z, wheel, swatch::TYRE, swatch::OLIVE_DRAB),
        );
    }

    // 4. Camouflage on the body sides between the wheels and on the cabin sides.
    if has(p, Feature::Camo) {
        let thick = 0.04 * b.width();
        let proud = 0.005 * b.width();
        let mut panels = Vec::new();
        for side in [1.0f32, -1.0] {
            panels.push(Panel {
                plane: at(b, 0, 0.5 + side * 0.49),
                outward: side,
                up: false,
                along: [at(b, 2, 0.28), at(b, 2, 0.72)],
                span: [at(b, 1, 0.26), at(b, 1, 0.54)],
                cols: 3,
                rows: 2,
            });
        }
        // The cabin roof and the rear deck behind the cabin, both level.
        for (y, x, z) in [
            (0.84, [0.24, 0.76], [0.37, 0.61]),
            (0.60, [0.22, 0.78], [0.13, 0.26]),
        ] {
            panels.push(Panel {
                plane: at(b, 1, y),
                outward: 1.0,
                up: true,
                along: [at(b, 2, z[0]), at(b, 2, z[1])],
                span: [at(b, 0, x[0]), at(b, 0, x[1])],
                cols: 2,
                rows: 2,
            });
        }
        let mut rng = site.rng("camo");
        for slab in camo_slabs(&panels, paint, &mut rng, thick, proud) {
            m.try_add(budget, slab.model);
        }
    }

    // 5-6. The roof gun ring and gun.
    if has(p, Feature::RoofGun) {
        let centre = at(b, 2, 0.50);
        let ring_r = 0.12 * b.width();
        let ring = solid::tube(
            &[
                ([0.0, at(b, 1, 0.84), centre], ring_r),
                ([0.0, at(b, 1, 0.88), centre], ring_r),
            ],
            site.detail().facets,
            0.0,
        );
        add(m, budget, ring, swatch::BLACK);
        if let Some(receiver) = share_box(b, [0.44, 0.875, 0.44], [0.56, 0.935, 0.58]) {
            add_box(m, budget, receiver, swatch::BLACK);
        }
        let barrel = solid::rod(
            [0.0, at(b, 1, 0.92), at(b, 2, 0.50)],
            [0.0, at(b, 1, 0.92), at(b, 2, 0.80)],
            0.02 * b.width(),
            site.detail().facets,
        );
        add(m, budget, barrel, swatch::BLACK);
    }

    // 7. The grille and lamps on the nose face, standing a little proud of it.
    if let Some(grille) = share_box(b, [0.30, 0.28, 0.965], [0.70, 0.42, 1.003]) {
        add_box(m, budget, grille, swatch::BLACK);
    }
    for lamp in [
        share_box(b, [0.14, 0.30, 0.965], [0.26, 0.40, 1.003]),
        share_box(b, [0.74, 0.30, 0.965], [0.86, 0.40, 1.003]),
    ]
    .into_iter()
    .flatten()
    {
        add_box(m, budget, lamp, swatch::WHITE);
    }

    // The tail: a dark plate between two ochre lamps, standing a little proud of the rear face.
    if let Some(plate) = share_box(b, [0.30, 0.30, -0.003], [0.70, 0.42, 0.02]) {
        add_box(m, budget, plate, swatch::BLACK);
    }
    for lamp in [
        share_box(b, [0.10, 0.36, -0.003], [0.20, 0.46, 0.02]),
        share_box(b, [0.80, 0.36, -0.003], [0.90, 0.46, 0.02]),
    ]
    .into_iter()
    .flatten()
    {
        add_box(m, budget, lamp, swatch::OCHRE);
    }
}

/// The tank hull: painted track runs, a sloped hull, a striped deck and tow hooks.
pub(super) fn tank_hull(p: &Params, site: &Site, b: Box3, budget: &mut Budget, m: &mut Model) {
    let (paint, trim) = colours(p);

    // 1. The tracks, one run a side.
    for (lo, hi, outer) in [
        ([0.0, 0.0, 0.0], [0.24, 0.50, 1.0], Side::W),
        ([0.76, 0.0, 0.0], [1.0, 0.50, 1.0], Side::E),
    ] {
        if let Some(track) = share_box(b, lo, hi) {
            m.try_add(
                budget,
                wheel::track_run(
                    track,
                    5,
                    outer,
                    flank(paint, p.paint == Paint::Brown),
                    swatch::BLACK,
                ),
            );
        }
    }

    // 2. The hull: taper sides all round except the flat top, which bands paint below.
    let hull = share_box(b, [0.20, 0.18, 0.02], [0.80, 0.78, 0.98]);
    if let Some(hull) = hull {
        let sides = taper_sides([0.04, 0.04, 0.18, 0.34], true);
        for (index, side) in sides.iter().enumerate() {
            if index != 4 {
                add(m, budget, in_box(side.clone(), hull), trim);
            }
        }
    }

    // 4. The deck: an engine-grille patch on the hull top and two hatch boxes.
    if let Some(hull) = share_box(b, [0.20, 0.18, 0.02], [0.80, 0.78, 0.98]) {
        let [hx0, _, hz0] = hull.min();
        let [hw, _, hl] = hull.size();
        let top = FaceFrame {
            o: [hx0 + 0.04 * hw, hull.max()[1], hz0 + 0.18 * hl],
            u: [0.0, 0.0, (1.0 - 0.18 - 0.34) * hl],
            v: [(1.0 - 2.0 * 0.04) * hw, 0.0, 0.0],
        };
        m.try_add(
            budget,
            bands::paint(
                &top,
                trim,
                &[Patch::new([0.06, 0.22, 0.34, 0.78], trim.darker(0.45))],
            ),
        );
    }
    for hatch in [
        share_box(b, [0.34, 0.74, 0.26], [0.44, 0.84, 0.40]),
        share_box(b, [0.56, 0.74, 0.26], [0.66, 0.84, 0.40]),
    ]
    .into_iter()
    .flatten()
    {
        add_box(m, budget, hatch, trim.darker(0.15));
    }

    // Camouflage, where the row asks for it, on the hull's exposed upper sides.
    if has(p, Feature::Camo) {
        let thick = 0.015 * b.width();
        let proud = 0.005 * b.width();
        let panels = [
            Panel {
                plane: at(b, 0, 0.5 + 0.2904),
                outward: 1.0,
                up: false,
                along: [at(b, 2, 0.15), at(b, 2, 0.75)],
                span: [at(b, 1, 0.60), at(b, 1, 0.72)],
                cols: 3,
                rows: 1,
            },
            Panel {
                plane: at(b, 0, 0.5 - 0.2904),
                outward: -1.0,
                up: false,
                along: [at(b, 2, 0.15), at(b, 2, 0.75)],
                span: [at(b, 1, 0.60), at(b, 1, 0.72)],
                cols: 3,
                rows: 1,
            },
        ];
        let mut rng = site.rng("camo");
        for slab in camo_slabs(&panels, trim, &mut rng, thick, proud) {
            m.try_add(budget, slab.model);
        }
    }

    // 5. Tow hooks and lamps at the front and rear ends.
    for hook in [
        share_box(b, [0.28, 0.26, 0.955], [0.34, 0.36, 1.0]),
        share_box(b, [0.66, 0.26, 0.955], [0.72, 0.36, 1.0]),
        share_box(b, [0.28, 0.26, 0.0], [0.34, 0.36, 0.045]),
        share_box(b, [0.66, 0.26, 0.0], [0.72, 0.36, 0.045]),
        share_box(b, [0.46, 0.30, 0.955], [0.54, 0.38, 1.0]),
    ]
    .into_iter()
    .flatten()
    {
        add_box(m, budget, hook, swatch::BLACK);
    }
}

/// The launcher truck: chassis, cab and wheels, then the hinged rack, its cell ends and rams.
pub(super) fn launcher_truck(p: &Params, site: &Site, b: Box3, budget: &mut Budget, m: &mut Model) {
    let (paint, _) = colours(p);

    // 1. The chassis.
    if let Some(chassis) = share_box(b, [0.12, 0.06, 0.02], [0.88, 0.12, 0.98]) {
        add_box(m, budget, chassis, swatch::GREY.darker(0.55));
    }

    // 2. The cab at the nose.
    if let Some(cab) = share_box(b, [0.04, 0.08, 0.80], [0.96, 0.30, 1.0]) {
        m.try_add(budget, body::cab(cab, 0.25, paint, swatch::BLUE));
    }

    // 3. The wheels: five axles along the truck.
    let wheel = Wheel::for_detail(0.10 * b.height(), 0.18 * b.width(), 0.5, site.detail());
    for z in [0.10, 0.22, 0.48, 0.62, 0.86] {
        m.try_add(
            budget,
            wheel::axle(b, z, wheel, swatch::TYRE, swatch::OLIVE_DRAB),
        );
    }

    // The rack's hinge frame: its own box (x across the truck, y its thickness, z its length
    // from the pivot) turned up toward the nose by the angle that puts its highest corner at
    // 0.96 of the box height, when raised.
    let pivot = b.point_at([0.5, 0.14, 0.20]);
    let rack_len = 0.62 * b.length();
    let rack_thick = 0.20 * b.height();
    let (rx0, rx1) = (at(b, 0, 0.08), at(b, 0, 0.92));
    let raised = has(p, Feature::RackRaised);
    let deg = if raised {
        // Highest corner: pivot_y + sin(theta)*len + cos(theta)*thick = 0.96 * height.
        let (a, c) = (rack_len, 0.96 * b.height() - pivot[1]);
        let r = a.hypot(rack_thick);
        let theta = ((c / r).clamp(-1.0, 1.0)).asin() - rack_thick.atan2(a);
        -theta.clamp(0.0, 1.2).to_degrees()
    } else {
        0.0
    };
    let hinge = Frame::rotate_deg(Axis::X, deg).then(Frame::translate(pivot));
    let Some(rack_box) = Box3::try_new([rx0, 0.0, 0.0], [rx1, rack_thick, rack_len]).ok() else {
        return;
    };

    // 4. The rack: taper sides all round except the free end, which the cell ends paint.
    let mut rack = Model::new();
    for (index, side) in taper_sides([0.0; 4], true).iter().enumerate() {
        if index != 3 {
            rack.add(in_box(side.clone(), rack_box), paint, Look::Flat);
        }
    }
    m.try_add(budget, rack.apply(hinge));

    // 5. The cell ends on the rack's free end face.
    let end = FaceFrame {
        o: [rx0, 0.0, rack_len],
        u: [rx1 - rx0, 0.0, 0.0],
        v: [0.0, rack_thick, 0.0],
    };
    let cells = bands::paint(
        &end,
        paint.darker(0.45),
        &bands::checks(&[swatch::BLACK, paint.darker(0.45)], 3, 2),
    );
    m.try_add(budget, cells.apply(hinge));

    // 6. The lift rams, raised only: from the chassis to the rack underside.
    if raised {
        let mut rams = Model::new();
        for x_share in [0.25, 0.75] {
            let x = at(b, 0, x_share);
            let top = hinge.apply_point([x, 0.1 * rack_thick, 0.45 * rack_len]);
            let foot = [x, at(b, 1, 0.10), at(b, 2, 0.34)];
            rams.add(
                solid::rod(foot, top, 0.02 * b.width(), site.detail().facets),
                swatch::CHROME,
                Look::Flat,
            );
        }
        m.try_add(budget, rams);
    }

    // 7. Camouflage on the cab sides and the rack's side faces.
    if has(p, Feature::Camo) {
        let thick = 0.015 * b.width();
        let proud = 0.005 * b.width();
        let mut rng = site.rng("camo");
        let cab_panels = [
            Panel {
                plane: at(b, 0, 0.96),
                outward: 1.0,
                up: false,
                along: [at(b, 2, 0.82), at(b, 2, 0.94)],
                span: [at(b, 1, 0.13), at(b, 1, 0.25)],
                cols: 3,
                rows: 2,
            },
            Panel {
                plane: at(b, 0, 0.04),
                outward: -1.0,
                up: false,
                along: [at(b, 2, 0.82), at(b, 2, 0.94)],
                span: [at(b, 1, 0.13), at(b, 1, 0.25)],
                cols: 3,
                rows: 2,
            },
        ];
        for slab in camo_slabs(&cab_panels, paint, &mut rng, thick, proud) {
            m.try_add(budget, slab.model);
        }
        let rack_panels = [
            Panel {
                plane: rx1,
                outward: 1.0,
                up: false,
                along: [0.08 * rack_len, 0.92 * rack_len],
                span: [0.15 * rack_thick, 0.85 * rack_thick],
                cols: 3,
                rows: 2,
            },
            Panel {
                plane: rx0,
                outward: -1.0,
                up: false,
                along: [0.08 * rack_len, 0.92 * rack_len],
                span: [0.15 * rack_thick, 0.85 * rack_thick],
                cols: 3,
                rows: 2,
            },
        ];
        for slab in camo_slabs(&rack_panels, paint, &mut rng, thick, proud) {
            m.try_add(budget, slab.model.apply(hinge));
        }
    }
}
