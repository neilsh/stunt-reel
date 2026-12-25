//! The military kinds' builders, in budget order.
//!
//! Every share is of the local box `b` (x across, y up, z tail to nose), built into the local
//! model the caller places by the row's heading frame.

use crate::parts::bands::{self, Patch};
use crate::parts::body::{self, Section};
use crate::parts::mark::{On, mark, rect};
use crate::parts::paint::Paint;
use crate::parts::wheel::{self, Wheel, rounded_track};
use crate::prelude::*;
use crate::solid::{self, Caps, SideShading, Solid, taper_sides};

use super::ordnance::{Axle, add_round, spindle};
use super::{Feature, Kind, Panel, Params, camo_slabs, colours, has};

/// The tank flank colour: every paint darkens a third.
fn flank(paint: Colour) -> Colour {
    paint.darker(0.3)
}

/// The unit-box `solid` (a [`solid::taper_sides`] side) carried into `b`.
///
/// `fit_box` would stretch each side's own bounds to `b`, which warps the sloped ones, so every
/// side of one taper box takes the same scale and shift instead.
fn in_box(solid: Solid, b: Box3) -> Solid {
    solid.scale(b.size()).translate(b.min())
}

/// Adds `solid` in `colour` to `m`, when `budget` can pay for it.
pub(super) fn add(m: &mut Model, budget: &mut Budget, solid: Solid, colour: Colour) {
    m.try_add_solid(budget, solid, colour, Look::Flat);
}

/// Adds the box `b` in `colour` to `m`, when `budget` can pay for it.
pub(super) fn add_box(m: &mut Model, budget: &mut Budget, b: Box3, colour: Colour) {
    add(m, budget, Solid::box_(b), colour);
}

/// The edge from `from` to `to`.
fn span([x0, y0, z0]: [f32; 3], [x1, y1, z1]: [f32; 3]) -> [f32; 3] {
    [x1 - x0, y1 - y0, z1 - z0]
}

/// The unit square of a mark's own frame.
const WHOLE: [[f32; 2]; 4] = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];

/// A flat rectangle from `x0..x1` and `z0..z1` at height `y`.
fn flat_rect(x0: f32, x1: f32, z0: f32, z1: f32, y: f32) -> [[f32; 3]; 4] {
    [[x0, y, z0], [x1, y, z0], [x1, y, z1], [x0, y, z1]]
}

/// The metres of share `s` along `axis` (0 is x, 1 is y, anything else is z) of `b`.
pub(super) fn at(b: Box3, axis: usize, s: f32) -> f32 {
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

/// Adds a roof gun's receiver, barrel and bore: `receiver` is its share box in `b`, and
/// `barrel` holds the y, tail z and nose z shares of the barrel line; `radii` are the barrel and
/// bore radii in metres.
fn roof_gun_parts(
    m: &mut Model,
    budget: &mut Budget,
    site: &Site,
    b: Box3,
    receiver: [[f32; 3]; 2],
    barrel: [f32; 3],
    radii: [f32; 2],
) {
    let [radius, bore] = radii;
    if let Some(receiver) = b.part(receiver[0], receiver[1]) {
        add_box(m, budget, receiver, swatch::BLACK);
    }
    let line = |z: f32| [0.0, at(b, 1, barrel[0]), at(b, 2, z)];
    let from = line(barrel[1]);
    let tip = line(barrel[2]);
    add(
        m,
        budget,
        solid::rod(from, tip, radius, site.detail().facets),
        swatch::BLACK,
    );
    let bore = solid::rod(
        [tip[0], tip[1], tip[2] - 0.016 * b.length()],
        [tip[0], tip[1], tip[2] + 0.004 * b.length()],
        bore,
        site.detail().facets,
    );
    add(m, budget, bore, swatch::GREY.darker(0.55));
}

/// The humvee: a lofted body, a raked cabin, two axles, camouflage, a roof gun and shield, a bull bar, a spare tyre and a grille.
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
        section(0.10, 0.22, 0.50, 0.60, 0.96, 0.99, 0.84),
        section(0.58, 0.22, 0.50, 0.60, 0.96, 0.99, 0.84),
        section(0.80, 0.22, 0.50, 0.57, 0.96, 0.99, 0.86),
        section(0.93, 0.26, 0.46, 0.52, 0.90, 0.96, 0.82),
        section(1.0, 0.32, 0.44, 0.48, 0.76, 0.84, 0.68),
    ];

    // 2. The camouflage on the body belt and cabin roof; the side windows stay clear.
    let mut panels = Vec::new();
    for side in [1.0f32, -1.0] {
        panels.push(Panel {
            // Below the flank's bend at half height, where the face is nearly upright.
            plane: at(b, 0, 0.5 + side * 0.4918),
            outward: side,
            up: false,
            along: [at(b, 2, 0.14), at(b, 2, 0.86)],
            span: [at(b, 1, 0.38), at(b, 1, 0.50)],
            cols: 5,
            rows: 2,
        });
    }
    // Top patches on the level cabin roof only.
    panels.push(Panel {
        plane: at(b, 1, 0.84),
        outward: 1.0,
        up: true,
        along: [at(b, 2, 0.36), at(b, 2, 0.62)],
        span: [at(b, 0, 0.16), at(b, 0, 0.84)],
        cols: 4,
        rows: 3,
    });
    let slabs = if has(p, Feature::Camo) {
        camo_slabs(&panels, &mut site.rng("camo"))
    } else {
        Vec::new()
    };
    let reach = 0.004 * b.width();
    let mut shell = body::body(b, &sections, paint);
    for slab in slabs.iter().filter(|s| s.panel < 2) {
        slab.lay(&panels, &mut shell, &mut Budget(u32::MAX), reach);
    }
    // The grille painted on the nose face and the dark plate on the tail.
    for (on, t) in [
        (On::Front(1.0), [0.32, 0.42]),
        (On::Back(0.0), [0.30, 0.42]),
    ] {
        mark(b, on, 0.005, &rect([0.30, 0.70], t), swatch::BLACK)
            .lay(&mut shell, &mut Budget(u32::MAX));
    }
    m.try_add(budget, shell);

    // 3. The cabin: taper sides all round, with the glass painted on the raked screen and sides.
    if let Some(cabin) = b.part([0.06, 0.56, 0.28], [0.94, 0.84, 0.74]) {
        let mut shell = Model::new();
        let free = &mut Budget(u32::MAX);
        for side in &taper_sides([0.10, 0.10, 0.14, 0.22], true) {
            add(&mut shell, free, in_box(side.clone(), cabin), paint);
        }
        let [x0, y0, _] = cabin.min();
        let z1 = cabin.max()[2];
        let [w, h, l] = cabin.size();
        let glass = FaceFrame {
            o: [x0 + 0.12 * w, y0 + 0.25 * h, z1 - 0.22 * l * 0.25],
            u: [0.76 * w, 0.0, 0.0],
            v: [0.0, 0.63 * h, -0.22 * l * 0.63],
        };
        shell.try_decal(
            free,
            &glass,
            0.004 * b.length(),
            &WHOLE,
            swatch::ROCK.darker(0.25),
        );
        // Side windows follow the cabin sides' slope, in a blue-grey rather than the screen's
        // blue, since an unmarked level blue face draws as water.
        let (y0, y1, z0, z1) = (0.62, 0.77, 0.35, 0.64);
        for east in [true, false] {
            let surface = |y: f32| {
                let t = (y - 0.56) / (0.84 - 0.56);
                if east {
                    0.94 - 0.088 * t
                } else {
                    0.06 + 0.088 * t
                }
            };
            let (from, to) = if east { (z1, z0) } else { (z0, z1) };
            let o = b.point_at([surface(y0), y0, from]);
            let along = b.point_at([surface(y0), y0, to]);
            let up = b.point_at([surface(y1), y1, from]);
            let window = FaceFrame {
                o,
                u: span(o, along),
                v: span(o, up),
            };
            shell.try_decal(free, &window, 0.004 * b.width(), &WHOLE, swatch::ROCK);
        }
        for slab in slabs.iter().filter(|s| s.panel == 2) {
            slab.lay(&panels, &mut shell, free, reach);
        }
        m.try_add(budget, shell);
    }

    // 4. The wheels: as tall as the body bottom, so the lowest rim corner stands on y = 0.
    let wheel = Wheel::for_detail(0.21 * b.height(), 0.17 * b.width(), 0.5, site.detail());
    for z in [0.18, 0.80] {
        m.try_add(
            budget,
            wheel::axle(b, z, wheel, swatch::TYRE, swatch::OLIVE_DRAB),
        );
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
        roof_gun_parts(
            m,
            budget,
            site,
            b,
            [[0.44, 0.875, 0.44], [0.56, 0.935, 0.58]],
            [0.92, 0.50, 0.80],
            [0.02 * b.width(), 0.021 * b.width()],
        );
        if let Some(shield) = b.part([0.37, 0.88, 0.64], [0.63, 1.0, 0.67]) {
            add_box(m, budget, shield, paint.darker(0.30));
        }
    }

    // 7. The lamps, standing a little proud of the nose face.
    for lamp in [
        b.part([0.14, 0.30, 0.965], [0.26, 0.40, 1.003]),
        b.part([0.74, 0.30, 0.965], [0.86, 0.40, 1.003]),
    ]
    .into_iter()
    .flatten()
    {
        add_box(m, budget, lamp, swatch::WHITE);
    }

    // A bull bar across the nose and a spare tyre on the tail.
    share_rod(
        m,
        budget,
        site,
        b,
        [[0.10, 0.20, 0.985], [0.90, 0.20, 0.985]],
        0.02 * b.width(),
        swatch::CHROME,
    );
    for [x0, x1] in [[0.24, 0.28], [0.72, 0.76]] {
        if let Some(mount) = b.part([x0, 0.20, 0.95], [x1, 0.30, 0.985]) {
            add_box(m, budget, mount, swatch::BLACK);
        }
    }
    // Its back end a hair behind the tail, so the two share no plane.
    share_rod(
        m,
        budget,
        site,
        b,
        [[0.5, 0.60, -0.005], [0.5, 0.60, 0.05]],
        0.13 * b.width(),
        swatch::TYRE,
    );

    // Two ochre lamps beside the tail plate.
    for lamp in [
        b.part([0.10, 0.36, -0.003], [0.20, 0.46, 0.02]),
        b.part([0.80, 0.36, -0.003], [0.90, 0.46, 0.02]),
    ]
    .into_iter()
    .flatten()
    {
        add_box(m, budget, lamp, swatch::OCHRE);
    }
}

/// A turretless tank hull: an open one's rim tops its box, a closed one's hatches do.
pub(super) fn tank_hull(p: &Params, site: &Site, b: Box3, budget: &mut Budget, m: &mut Model) {
    let deck = if has(p, Feature::OpenTop) { 1.0 } else { 0.929 };
    if let Some(b) = b.part([0.0, 0.0, 0.0], [1.0, deck, 1.0]) {
        hull_to_deck(p, site, b, budget, m);
    }
}

/// The tank hull: painted track runs, a sloped hull, a striped deck or open well and tow hooks,
/// in the box `b` whose top is the deck; a closed hull's hatches stand above it.
fn hull_to_deck(p: &Params, site: &Site, b: Box3, budget: &mut Budget, m: &mut Model) {
    let (paint, trim) = colours(p);

    // 1. The tracks, one run a side: black rubber on a tank (as the game's tanks draw them),
    // the hull's own flank colour on a bare hull.
    let belt = if p.kind == Kind::Tank {
        swatch::BLACK.lighter(0.08)
    } else {
        flank(paint)
    };
    for (lo, hi, outer) in [
        ([0.0, 0.0, 0.0], [0.24, 0.641, 1.0], Side::W),
        ([0.76, 0.0, 0.0], [1.0, 0.641, 1.0], Side::E),
    ] {
        if let Some(track) = b.part(lo, hi) {
            m.try_add(
                budget,
                wheel::track_run(track, 6, outer, belt, swatch::BLACK),
            );
        }
    }

    // 2. The camouflage, where the row asks for it: the hull's upper sides and the deck.
    let mut panels = Vec::new();
    for (outward, plane) in [(1.0, at(b, 0, 0.7808)), (-1.0, at(b, 0, 0.2192))] {
        panels.push(Panel {
            plane,
            outward,
            up: false,
            along: [at(b, 2, 0.15), at(b, 2, 0.75)],
            span: [at(b, 1, 0.769), at(b, 1, 0.923)],
            cols: 3,
            rows: 1,
        });
    }
    // The deck patch keeps clear of the hatches.
    panels.push(Panel {
        plane: at(b, 1, 1.0),
        outward: 1.0,
        up: true,
        along: [at(b, 2, 0.42), at(b, 2, 0.62)],
        span: [at(b, 0, 0.24), at(b, 0, 0.76)],
        cols: 4,
        rows: 2,
    });
    let slabs = if has(p, Feature::Camo) {
        camo_slabs(&panels, &mut site.rng("camo"))
    } else {
        Vec::new()
    };
    let open = has(p, Feature::OpenTop);

    // 3. The hull: taper sides all round except the flat top, which bands paint.
    if let Some(hull) = b.part([0.20, 0.231, 0.02], [0.80, 1.0, 0.98]) {
        let mut shell = Model::new();
        let free = &mut Budget(u32::MAX);
        let sides = taper_sides([0.04, 0.04, 0.18, 0.34], true);
        for (index, side) in sides.iter().enumerate() {
            if index != 4 {
                add(&mut shell, free, in_box(side.clone(), hull), trim);
            }
        }
        // The deck: an engine-grille patch painted in the hull top.
        if !open {
            let [hx0, _, hz0] = hull.min();
            let [hw, _, hl] = hull.size();
            let top = FaceFrame {
                o: [hx0 + 0.04 * hw, hull.max()[1], hz0 + 0.18 * hl],
                u: [0.0, 0.0, (1.0 - 0.18 - 0.34) * hl],
                v: [(1.0 - 2.0 * 0.04) * hw, 0.0, 0.0],
            };
            shell.push(bands::paint(
                &top,
                trim,
                &[Patch::new([0.06, 0.22, 0.34, 0.78], trim.darker(0.45))],
            ));
        }
        for slab in slabs.iter().filter(|s| !(open && s.panel == 2)) {
            slab.lay(&panels, &mut shell, free, 0.005 * b.width());
        }
        m.try_add(budget, shell);
    }

    // 4. Two hatch boxes on the deck, or an open well.
    if open {
        open_top(b, trim, budget, m);
    } else {
        for hatch in [
            b.part([0.34, 1.0, 0.26], [0.44, 1.077, 0.40]),
            b.part([0.56, 1.0, 0.26], [0.66, 1.077, 0.40]),
        ]
        .into_iter()
        .flatten()
        {
            add_box(m, budget, hatch, trim.darker(0.15));
        }
    }

    // 5. Tow hooks and lamps at the front and rear ends.
    for hook in [
        b.part([0.28, 0.333, 0.86], [0.34, 0.462, 1.0]),
        b.part([0.66, 0.333, 0.86], [0.72, 0.462, 1.0]),
        b.part([0.28, 0.333, 0.0], [0.34, 0.462, 0.08]),
        b.part([0.66, 0.333, 0.0], [0.72, 0.462, 0.08]),
        b.part([0.46, 0.385, 0.84], [0.54, 0.487, 1.0]),
    ]
    .into_iter()
    .flatten()
    {
        add_box(m, budget, hook, swatch::BLACK);
    }
}

/// The open well of an `open_top` tank hull: a rim of four flat strips round the hull top,
/// four inward walls down to a dark floor, a bench strip along each side and one crossbar.
fn open_top(b: Box3, trim: Colour, budget: &mut Budget, m: &mut Model) {
    let Some(hull) = b.part([0.20, 0.231, 0.02], [0.80, 1.0, 0.98]) else {
        return;
    };
    let [hx0, _, hz0] = hull.min();
    let [hw, _, hl] = hull.size();
    let x0 = hx0 + 0.04 * hw;
    let x1 = hx0 + 0.96 * hw;
    let z0 = hz0 + 0.18 * hl;
    let z1 = hz0 + 0.66 * hl;
    let top = hull.max()[1];
    let floor = at(b, 1, 0.577);
    let rim_x = 0.1 * (x1 - x0);
    let rim_z = 0.1 * (z1 - z0);
    let (ix0, ix1) = (x0 + rim_x, x1 - rim_x);
    let (iz0, iz1) = (z0 + rim_z, z1 - rim_z);

    // The rim, walls and floor are the largest faces of the well and are spent together.
    let mut well = Model::new();
    for strip in [
        flat_rect(x0, x1, z0, iz0, top),
        flat_rect(x0, x1, iz1, z1, top),
        flat_rect(x0, ix0, iz0, iz1, top),
        flat_rect(ix1, x1, iz0, iz1, top),
    ] {
        well.add(solid::facing(&strip, [0.0, 1.0, 0.0]), trim, Look::Flat);
    }
    let walls = [
        (
            [
                [ix0, floor, iz0],
                [ix1, floor, iz0],
                [ix1, top, iz0],
                [ix0, top, iz0],
            ],
            [0.0, 0.0, 1.0],
        ),
        (
            [
                [ix0, floor, iz1],
                [ix1, floor, iz1],
                [ix1, top, iz1],
                [ix0, top, iz1],
            ],
            [0.0, 0.0, -1.0],
        ),
        (
            [
                [ix0, floor, iz0],
                [ix0, floor, iz1],
                [ix0, top, iz1],
                [ix0, top, iz0],
            ],
            [1.0, 0.0, 0.0],
        ),
        (
            [
                [ix1, floor, iz0],
                [ix1, floor, iz1],
                [ix1, top, iz1],
                [ix1, top, iz0],
            ],
            [-1.0, 0.0, 0.0],
        ),
    ];
    for (ring, inward) in walls {
        well.add(solid::facing(&ring, inward), trim.darker(0.45), Look::Flat);
    }
    well.add(
        solid::facing(&flat_rect(ix0, ix1, iz0, iz1, floor), [0.0, 1.0, 0.0]),
        swatch::BLACK,
        Look::Flat,
    );
    m.try_add(budget, well);

    // The benches and crossbar sit low in the well; the crossbar goes last.
    let bench = 0.12 * (ix1 - ix0);
    let seat = floor + 0.1 * (top - floor);
    for box_ in [
        Box3::try_new([ix0, floor, iz0], [ix0 + bench, seat, iz1]),
        Box3::try_new([ix1 - bench, floor, iz0], [ix1, seat, iz1]),
    ]
    .into_iter()
    .flatten()
    {
        add_box(m, budget, box_, trim.darker(0.25));
    }
    let z_mid = f32::midpoint(iz0, iz1);
    let bar = 0.04 * (iz1 - iz0);
    if let Ok(crossbar) = Box3::try_new(
        [ix0 + bench, floor, z_mid - bar],
        [ix1 - bench, seat, z_mid + bar],
    ) {
        add_box(m, budget, crossbar, trim.darker(0.15));
    }
}

/// The five-axle missile carrier: a low bed, one long missile down the middle and a split cab.
fn missile_carrier(p: &Params, site: &Site, b: Box3, budget: &mut Budget, m: &mut Model) {
    let (paint, _) = colours(p);
    let dark = paint.darker(0.12);

    tapered_box(
        m,
        budget,
        b,
        [[0.14, 0.20, 0.02], [0.86, 0.36, 0.96]],
        [0.0, 0.0, 0.02, 0.02],
        swatch::BLACK,
        true,
    );
    let wheel = Wheel::for_detail(0.20 * b.height(), 0.20 * b.width(), 0.5, site.detail());
    for z in [0.11, 0.30, 0.49, 0.72, 0.90] {
        m.try_add(
            budget,
            wheel::axle(b, z, wheel, swatch::TYRE, paint.darker(0.3)),
        );
    }
    if let Some(bed_box) = b.part([0.0, 0.0, 0.01], [1.0, 1.0, 1.0]) {
        let bed = [
            Section {
                at: 0.0,
                y0: 0.34,
                belt: 0.42,
                y1: 0.50,
                bottom: 0.80,
                shoulder: 0.94,
                top: 0.86,
            },
            Section {
                at: 0.74,
                y0: 0.34,
                belt: 0.42,
                y1: 0.50,
                bottom: 0.80,
                shoulder: 0.94,
                top: 0.86,
            },
        ];
        m.try_add(budget, body::body(bed_box, &bed, dark));
    }

    // The missile and its dark nose, a twelve-sided Gouraud spindle down the bed.
    let centre = b.point_at([0.5, 0.71, 0.0]);
    let axle = Axle {
        centre: [centre[0], centre[1]],
        radius: [b.width(), b.height()],
    };
    if let Some(body) = spindle(
        b,
        axle,
        &[[0.02, 0.18], [0.05, 0.27], [0.74, 0.27], [0.83, 0.21]],
        12,
    ) {
        add_round(m, budget, body, paint.lighter(0.12));
    }
    if let Some(nose) = spindle(b, axle, &[[0.83, 0.205], [0.91, 0.14], [0.975, 0.035]], 12) {
        add_round(m, budget, nose, swatch::NAVY_GREY.darker(0.4));
    }
    for z in [0.16, 0.42, 0.66] {
        if let Some(band) = spindle(b, axle, &[[z, 0.285], [z + 0.02, 0.285]], 12) {
            add_round(m, budget, band, paint.darker(0.35));
        }
        tapered_box(
            m,
            budget,
            b,
            [[0.12, 0.48, z - 0.02], [0.88, 0.60, z + 0.04]],
            [0.12, 0.12, 0.1, 0.1],
            paint.darker(0.3),
            true,
        );
    }

    // The split cab and its joining nose.
    if let Some(nose_box) = b.part([0.0, 0.28, 0.79], [1.0, 0.56, 1.0]) {
        let nose = [
            Section {
                at: 0.0,
                y0: 0.0,
                belt: 0.5,
                y1: 1.0,
                bottom: 0.92,
                shoulder: 1.0,
                top: 0.96,
            },
            Section {
                at: 0.72,
                y0: 0.0,
                belt: 0.5,
                y1: 1.0,
                bottom: 0.92,
                shoulder: 1.0,
                top: 0.96,
            },
            Section {
                at: 1.0,
                y0: 0.14,
                belt: 0.45,
                y1: 0.72,
                bottom: 0.80,
                shoulder: 0.92,
                top: 0.84,
            },
        ];
        m.try_add(budget, body::body(nose_box, &nose, dark));
    }
    for x in [[0.02, 0.28], [0.72, 0.98]] {
        if let Some(cab) = b.part([x[0], 0.54, 0.79], [x[1], 0.88, 0.965]) {
            m.try_add(budget, body::cab(cab, 0.38, dark, swatch::GLASS));
        }
    }
    for x in [[0.08, 0.20], [0.80, 0.92]] {
        tapered_box(
            m,
            budget,
            b,
            [[x[0], 0.36, 0.97], [x[1], 0.43, 1.006]],
            [0.1; 4],
            swatch::YELLOW,
            true,
        );
    }
}

/// The launcher truck: chassis, cab and wheels, then the hinged rack, its cell ends and rams.
pub(super) fn launcher_truck(p: &Params, site: &Site, b: Box3, budget: &mut Budget, m: &mut Model) {
    if has(p, Feature::Missile) {
        missile_carrier(p, site, b, budget, m);
        return;
    }
    let (paint, _) = colours(p);
    let trailer = has(p, Feature::TrailerRail);
    let pods = has(p, Feature::Pods);

    // 1. The chassis.
    let raised = has(p, Feature::RackRaised);
    // The `y` shares of the chassis, cab and lockers: each load reaches its own height.
    let (chassis, cab, locker) = if pods {
        ([0.096, 0.192], [0.128, 0.48], [0.144, 0.32])
    } else if trailer {
        ([0.115, 0.231], [0.154, 0.577], [0.173, 0.385])
    } else if raised {
        ([0.06, 0.12], [0.08, 0.30], [0.09, 0.20])
    } else {
        ([0.176, 0.353], [0.235, 0.882], [0.265, 0.588])
    };
    let chassis_tail = if trailer { 0.286 } else { 0.0 };
    if let Some(chassis) = b.part([0.12, chassis[0], chassis_tail], [0.88, chassis[1], 0.98]) {
        add_box(m, budget, chassis, swatch::GREY.darker(0.55));
    }

    // 2. The cab at the nose.
    // A truck with its own rack, stowed or raised, takes camouflage on its cab roof; the cab's
    // side panels are left plain, since the wheels reach up into them.
    let own_rack = !trailer && !pods;
    let camo = own_rack && has(p, Feature::Camo);
    let mut rng = site.rng("camo");
    let cab_roof = [Panel {
        plane: at(b, 1, cab[1]),
        outward: 1.0,
        up: true,
        along: [at(b, 2, 0.816), at(b, 2, 0.959)],
        span: [at(b, 0, 0.12), at(b, 0, 0.88)],
        cols: 3,
        rows: 2,
    }];
    let roof_slabs = if camo {
        camo_slabs(&cab_roof, &mut rng)
    } else {
        Vec::new()
    };
    if let Some(cab) = b.part([0.04, cab[0], 0.796], [0.96, cab[1], 1.0]) {
        let mut shell = body::cab(cab, 0.25, paint, swatch::ROCK.darker(0.25));
        for slab in &roof_slabs {
            slab.lay(
                &cab_roof,
                &mut shell,
                &mut Budget(u32::MAX),
                0.005 * b.width(),
            );
        }
        m.try_add(budget, shell);
    }
    // Two stowage boxes hang from the chassis between the axles.
    for (x0, x1) in [(0.03, 0.14), (0.86, 0.97)] {
        if let Some(locker) = b.part([x0, locker[0], 0.51], [x1, locker[1], 0.735]) {
            add_box(m, budget, locker, paint.darker(0.32));
        }
    }

    // 3. The wheels: five axles along the truck, round at each load's height.
    let radius = if pods {
        0.13
    } else if trailer {
        0.145
    } else if raised {
        0.10
    } else {
        0.165
    };
    let wheel = Wheel::for_detail(radius * b.height(), 0.18 * b.width(), 0.5, site.detail());
    let main_axles: &[f32] = if trailer {
        &[0.469, 0.612, 0.857]
    } else {
        &[0.082, 0.204, 0.469, 0.612, 0.857]
    };
    for &z in main_axles {
        m.try_add(
            budget,
            wheel::axle(b, z, wheel, swatch::TYRE, swatch::OLIVE_DRAB),
        );
    }

    if !trailer && !pods {
        // The rack's hinge frame: its own box (x across the truck, y its thickness, z its length
        // from the pivot) turned up toward the nose by the angle that puts its highest corner at
        // the top of the box, when raised.
        let (pivot_y, thick) = if raised { (0.14, 0.20) } else { (0.412, 0.588) };
        let pivot = b.point_at([0.5, pivot_y, 0.184]);
        let rack_len = 0.633 * b.length();
        let rack_thick = thick * b.height();
        let (rx0, rx1) = (at(b, 0, 0.08), at(b, 0, 0.92));
        let deg = if raised {
            // Highest corner: pivot_y + sin(theta)*len + cos(theta)*thick = height.
            let (a, c) = (rack_len, b.height() - pivot[1]);
            let r = a.hypot(rack_thick);
            let theta = ((c / r).clamp(-1.0, 1.0)).asin() - rack_thick.atan2(a);
            -theta.clamp(0.0, 1.2).to_degrees()
        } else {
            0.0
        };
        let hinge = Frame::rotate_deg(Axis::X, deg).then(Frame::translate(pivot));
        let Some(rack_box) = Box3::try_new([rx0, 0.0, 0.0], [rx1, rack_thick, rack_len]).ok()
        else {
            return;
        };

        // 4. The rack: taper sides all round except the free end, which the cell ends paint.
        let mut rack = Model::new();
        for (index, side) in taper_sides([0.0; 4], true).iter().enumerate() {
            if index != 3 {
                rack.add(in_box(side.clone(), rack_box), paint, Look::Flat);
            }
        }
        // Camouflage is painted on the rack before it turns.
        // A stowed rack's sides lie among the wheels, so it covers only its top then.
        let mut rack_panels = vec![Panel {
            plane: rack_thick,
            outward: 1.0,
            up: true,
            along: [0.08 * rack_len, 0.92 * rack_len],
            span: [rx0, rx1],
            cols: 3,
            rows: 2,
        }];
        if raised {
            for (plane, outward) in [(rx1, 1.0), (rx0, -1.0)] {
                rack_panels.push(Panel {
                    plane,
                    outward,
                    up: false,
                    along: [0.08 * rack_len, 0.92 * rack_len],
                    span: [0.15 * rack_thick, 0.85 * rack_thick],
                    cols: 3,
                    rows: 2,
                });
            }
        }
        if camo {
            for slab in camo_slabs(&rack_panels, &mut rng) {
                slab.lay(
                    &rack_panels,
                    &mut rack,
                    &mut Budget(u32::MAX),
                    0.005 * b.width(),
                );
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
                let foot = [x, at(b, 1, 0.10), at(b, 2, 0.327)];
                rams.add(
                    solid::rod(foot, top, 0.02 * b.width(), site.detail().facets),
                    swatch::CHROME,
                    Look::Flat,
                );
            }
            m.try_add(budget, rams);
        }
    } else if pods {
        if let Some(bed) = b.part([0.16, 0.224, 0.02], [0.84, 0.352, 0.776]) {
            add_box(m, budget, bed, swatch::GREY.darker(0.25));
        }
        for z in [0.327, 0.653] {
            if let Some(saddle) = b.part([0.20, 0.656, z - 0.051], [0.80, 0.816, z + 0.051]) {
                add_box(m, budget, saddle, swatch::GREY.darker(0.38));
            }
            for x in [0.28, 0.72] {
                share_rod(
                    m,
                    budget,
                    site,
                    b,
                    [[x, 0.352, z], [x, 0.784, z]],
                    0.045 * b.width(),
                    swatch::GREY.darker(0.32),
                );
            }
        }
        for x_share in [0.28, 0.72] {
            let x = at(b, 0, x_share);
            let y = at(b, 1, 0.88);
            let radius = 0.12 * b.height();
            share_rod(
                m,
                budget,
                site,
                b,
                [[x_share, 0.88, 0.286], [x_share, 0.88, 0.663]],
                radius,
                paint.darker(0.08),
            );
            let nose = Solid::cone(radius, 0.0, 0.102 * b.length(), site.detail().facets)
                .rotate_deg(Axis::X, 90.0)
                .translate([x, y, at(b, 2, 0.663)]);
            add(m, budget, nose, swatch::ROCK.darker(0.12));
        }
    } else {
        if let Some(deck) = b.part([0.18, 0.154, 0.0], [0.82, 0.423, 0.347]) {
            add_box(m, budget, deck, swatch::GREY.darker(0.25));
        }
        let wheel = Wheel::for_detail(0.145 * b.height(), 0.13 * b.width(), 0.5, site.detail());
        for z in [0.061, 0.224] {
            m.try_add(budget, wheel::axle(b, z, wheel, swatch::TYRE, swatch::GREY));
        }
        // The rocket rack lies on the trailer, hinged at its tail end and tilted up toward the
        // cab, its free end a block of rocket cells facing forward.
        let pivot = b.point_at([0.5, 0.462, 0.327]);
        let rack_len = 0.379 * b.length();
        let rack_thick = 0.231 * b.height();
        let (rx0, rx1) = (at(b, 0, 0.20), at(b, 0, 0.80));
        let hinge = Frame::rotate_deg(Axis::X, -16.6).then(Frame::translate(pivot));
        let Some(rack_box) = Box3::try_new([rx0, 0.0, 0.0], [rx1, rack_thick, rack_len]).ok()
        else {
            return;
        };
        let mut rack = Model::new();
        for (index, side) in taper_sides([0.0; 4], true).iter().enumerate() {
            if index != 3 && index != 4 {
                rack.add(
                    in_box(side.clone(), rack_box),
                    swatch::GREY.darker(0.20),
                    Look::Flat,
                );
            }
        }
        m.try_add(budget, rack.apply(hinge));
        let end = FaceFrame {
            o: [rx0, 0.0, rack_len],
            u: [rx1 - rx0, 0.0, 0.0],
            v: [0.0, rack_thick, 0.0],
        };
        let cells = bands::paint(
            &end,
            paint.darker(0.45),
            &bands::checks(&[swatch::BLACK, paint.darker(0.45)], 4, 2),
        );
        m.try_add(budget, cells.apply(hinge));
        // The rockets' backs show as stripes along the rack's top.
        let top = FaceFrame {
            o: [rx0, rack_thick, 0.0],
            u: [0.0, 0.0, rack_len],
            v: [rx1 - rx0, 0.0, 0.0],
        };
        let rockets = bands::paint(
            &top,
            swatch::GREY.darker(0.20),
            &bands::checks(&[swatch::ROCK, swatch::GREY.darker(0.40)], 1, 8),
        );
        m.try_add(budget, rockets.apply(hinge));
        for x in [0.30, 0.70] {
            share_rod(
                m,
                budget,
                site,
                b,
                [[x, 0.154, 0.49], [x, 0.769, 0.633]],
                0.02 * b.width(),
                swatch::CHROME,
            );
        }
    }
}

/// Adds the sides of a faceted body box, optionally leaving its top open.
pub(super) fn tapered_box(
    m: &mut Model,
    budget: &mut Budget,
    b: Box3,
    shares: [[f32; 3]; 2],
    insets: [f32; 4],
    colour: Colour,
    top: bool,
) {
    if let Some(part) = b.part(shares[0], shares[1]) {
        for (index, side) in taper_sides(insets, true).iter().enumerate() {
            if top || index != 4 {
                add(m, budget, in_box(side.clone(), part), colour);
            }
        }
    }
}

/// Adds a rod between shares of `b`.
pub(super) fn share_rod(
    m: &mut Model,
    budget: &mut Budget,
    site: &Site,
    b: Box3,
    endpoints: [[f32; 3]; 2],
    radius: f32,
    colour: Colour,
) {
    add(
        m,
        budget,
        solid::rod(
            b.point_at(endpoints[0]),
            b.point_at(endpoints[1]),
            radius,
            site.detail().facets,
        ),
        colour,
    );
}

/// [`share_rod`] with smooth, Gouraud-shaded sides.
fn share_bar(
    m: &mut Model,
    budget: &mut Budget,
    site: &Site,
    b: Box3,
    endpoints: [[f32; 3]; 2],
    radius: f32,
    colour: Colour,
) {
    let [from, to] = endpoints.map(|p| b.point_at(p));
    add_round(
        m,
        budget,
        round_bar(from, to, radius, site.detail().facets),
        colour,
    );
}

/// A gun barrel from `endpoints[0]` to its muzzle `endpoints[1]`, capped there by a black bore.
///
/// A short black collar a little wider than the barrel ends a hair past the muzzle, so the
/// barrel's end reads as a black circle.
pub(super) fn gun_barrel(
    m: &mut Model,
    budget: &mut Budget,
    site: &Site,
    b: Box3,
    endpoints: [[f32; 3]; 2],
    radius: f32,
    colour: Colour,
) {
    share_rod(m, budget, site, b, endpoints, radius, colour);
    let (from, tip) = (b.point_at(endpoints[0]), b.point_at(endpoints[1]));
    let d = [tip[0] - from[0], tip[1] - from[1], tip[2] - from[2]];
    let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    if len <= f32::EPSILON {
        return;
    }
    let at_tip = |back: f32| {
        let k = back / len;
        [tip[0] + d[0] * k, tip[1] + d[1] * k, tip[2] + d[2] * k]
    };
    let reach = 0.004 * b.length();
    let collar = 0.016 * b.length();
    add(
        m,
        budget,
        solid::rod(
            at_tip(-collar),
            at_tip(reach),
            1.05 * radius,
            site.detail().facets,
        ),
        swatch::BLACK,
    );
}

/// A long armoured car with a sloped hull and four wheel axles.
pub(super) fn armoured_car(p: &Params, site: &Site, b: Box3, budget: &mut Budget, m: &mut Model) {
    let (paint, trim) = colours(p);
    // Cabs and a missile stand well above the hull; without them the hatch is the top.
    let cabbed = has(p, Feature::SplitCab) || has(p, Feature::Missile);
    // Each section's `[y0, belt, y1]`.
    let heights = if cabbed {
        [
            [0.271, 0.507, 0.654],
            [0.19, 0.564, 0.722],
            [0.19, 0.564, 0.722],
            [0.338, 0.541, 0.631],
        ]
    } else {
        [
            [0.343, 0.643, 0.829],
            [0.257, 0.714, 0.914],
            [0.257, 0.714, 0.914],
            [0.429, 0.686, 0.80],
        ]
    };
    // `[at, bottom, shoulder, top]` of each section.
    let plan = [
        [0.0, 0.72, 0.92, 0.72],
        [0.12, 0.92, 1.0, 0.92],
        [0.78, 0.92, 1.0, 0.90],
        [1.0, 0.70, 0.88, 0.72],
    ];
    let sections: Vec<Section> = plan
        .into_iter()
        .zip(heights)
        .map(|([at, bottom, shoulder, top], [y0, belt, y1])| Section {
            at,
            y0,
            belt,
            y1,
            bottom,
            shoulder,
            top,
        })
        .collect();
    m.try_add(budget, body::body(b, &sections, paint));
    // The far rows' plain tyres are larger, to read at their distance.
    let far = site.budget < 600;
    let radius = if far { 0.21 } else { 0.17 };
    let wheel = Wheel::for_detail(radius * b.height(), 0.12 * b.width(), 0.55, site.detail());
    if far {
        // Far tiers: plain tyres without hubs or axle bars, so all four axles, the cabs and the
        // missile fit the budget alongside the hull.
        let sides = if site.budget < 300 { 4 } else { 8 };
        let plain = Wheel { sides, ..wheel };
        let y = b.min()[1] + plain.drop();
        let half_w = 0.5 * plain.width;
        for z in [0.16, 0.38, 0.62, 0.84] {
            let zz = b.min()[2] + z * b.length();
            let mut axle = Model::new();
            for x in [b.min()[0] + half_w, b.max()[0] - half_w] {
                axle.add(
                    solid::rod(
                        [x - half_w, y, zz],
                        [x + half_w, y, zz],
                        plain.radius,
                        plain.sides,
                    ),
                    swatch::TYRE,
                    Look::Flat,
                );
            }
            m.try_add(budget, axle);
        }
    } else {
        for z in [0.16, 0.38, 0.62, 0.84] {
            m.try_add(
                budget,
                wheel::axle(b, z, wheel, swatch::TYRE, swatch::OLIVE_DRAB),
            );
        }
    }
    if has(p, Feature::Base) {
        let y = at(b, 1, 0.733);
        let ring = solid::tube(
            &[
                ([at(b, 0, 0.5), y, at(b, 2, 0.54)], 0.16 * b.width()),
                (
                    [at(b, 0, 0.5), y + 0.028 * b.height(), at(b, 2, 0.54)],
                    0.16 * b.width(),
                ),
            ],
            site.detail().facets,
            0.0,
        );
        add(m, budget, ring, swatch::BLACK);
        share_rod(
            m,
            budget,
            site,
            b,
            [[0.34, 0.755, 0.42], [0.5, 0.857, 0.54]],
            0.026 * b.width(),
            trim,
        );
        share_rod(
            m,
            budget,
            site,
            b,
            [[0.66, 0.755, 0.42], [0.5, 0.857, 0.54]],
            0.026 * b.width(),
            trim,
        );
    } else {
        let [y0, y1] = if cabbed { [0.699, 0.789] } else { [0.886, 1.0] };
        if let Some(hatch) = b.part([0.37, y0, 0.48], [0.63, y1, 0.62]) {
            add_box(m, budget, hatch, trim.darker(0.18));
        }
    }
    if has(p, Feature::SplitCab) {
        // Two raised cab blocks at the nose corners with a gap between them.
        for (x0, x1) in [(0.02, 0.28), (0.72, 0.98)] {
            tapered_box(
                m,
                budget,
                b,
                [[x0, 0.699, 0.64], [x1, 0.947, 0.96]],
                [0.10, 0.10, 0.0, 0.30],
                swatch::ROCK.darker(0.12),
                true,
            );
        }
    }
    if has(p, Feature::Missile) {
        // A missile lies along the centre line between the cabs, on two saddles.
        share_rod(
            m,
            budget,
            site,
            b,
            [[0.5, 0.902, 0.10], [0.5, 0.902, 0.84]],
            0.10 * b.width(),
            paint.darker(0.25),
        );
        let nose = Solid::cone(
            0.055 * b.width(),
            0.0,
            0.12 * b.length(),
            site.detail().facets,
        )
        .rotate_deg(Axis::X, 90.0)
        .translate([at(b, 0, 0.5), at(b, 1, 0.879), at(b, 2, 0.84)]);
        add(m, budget, nose, swatch::ROCK.darker(0.12));
        for z in [0.22, 0.74] {
            if let Some(saddle) = b.part([0.44, 0.71, z - 0.02], [0.56, 0.84, z + 0.02]) {
                add_box(m, budget, saddle, paint.darker(0.35));
            }
        }
    }
}

/// A wedge-bowed tank with skirted tracks, a six-sided turret set back on the hull, a short gun
/// with a muzzle brake, a snorkel and a log across the stern.
fn wedge_tank(p: &Params, site: &Site, b: Box3, budget: &mut Budget, m: &mut Model) {
    let (paint, _) = colours(p);
    let dark = paint.darker(0.22);
    let hull = [
        Section {
            at: 0.0,
            y0: 0.30,
            belt: 0.50,
            y1: 0.66,
            bottom: 0.70,
            shoulder: 0.90,
            top: 0.72,
        },
        Section {
            at: 0.12,
            y0: 0.06,
            belt: 0.46,
            y1: 0.76,
            bottom: 0.72,
            shoulder: 1.0,
            top: 0.76,
        },
        Section {
            at: 0.72,
            y0: 0.06,
            belt: 0.46,
            y1: 0.76,
            bottom: 0.72,
            shoulder: 1.0,
            top: 0.76,
        },
        Section {
            at: 1.0,
            y0: 0.50,
            belt: 0.53,
            y1: 0.56,
            bottom: 0.62,
            shoulder: 0.74,
            top: 0.62,
        },
    ];
    m.try_add(budget, body::body(b, &hull, dark));
    for (lo, hi, outer) in [
        ([0.0, 0.0, 0.10], [0.16, 0.40, 0.78], Side::W),
        ([0.84, 0.0, 0.10], [1.0, 0.40, 0.78], Side::E),
    ] {
        if let Some(track) = b.part(lo, hi) {
            m.try_add(
                budget,
                wheel::track_run(track, 6, outer, swatch::TYRE, paint.darker(0.45)),
            );
        }
    }
    // Armoured side skirts over the upper run of each track.
    for x in [[0.0, 0.17], [0.83, 1.0]] {
        tapered_box(
            m,
            budget,
            b,
            [[x[0], 0.30, 0.08], [x[1], 0.44, 0.82]],
            [0.02, 0.02, 0.05, 0.10],
            paint,
            true,
        );
    }
    // A six-sided turret set back over the hull, with a stowage bustle behind it.
    let turret = |y: f32, pull: f32| -> Vec<[f32; 3]> {
        [
            [0.36, 0.30],
            [0.64, 0.30],
            [0.76, 0.42],
            [0.60, 0.60],
            [0.40, 0.60],
            [0.24, 0.42],
        ]
        .map(|[x, z]| [x + (0.5 - x) * pull, y, z + (0.45 - z) * pull])
        .to_vec()
    };
    if let Some(turret) = slab(b, &[turret(0.75, 0.0), turret(0.98, 0.25)]) {
        add(m, budget, turret, paint.lighter(0.1));
    }
    tapered_box(
        m,
        budget,
        b,
        [[0.32, 0.76, 0.20], [0.68, 0.92, 0.31]],
        [0.08; 4],
        paint.darker(0.3),
        true,
    );
    let w = b.width();
    let gun = swatch::NAVY_GREY.darker(0.35);
    add_round(
        m,
        budget,
        round_bar(
            b.point_at([0.5, 0.87, 0.55]),
            b.point_at([0.5, 0.88, 0.80]),
            0.032 * w,
            8,
        ),
        gun,
    );
    tapered_box(
        m,
        budget,
        b,
        [[0.43, 0.82, 0.78], [0.57, 0.94, 0.83]],
        [0.1; 4],
        swatch::BLACK,
        true,
    );
    // A snorkel tube and an unditching log lashed across the stern.
    share_bar(
        m,
        budget,
        site,
        b,
        [[0.30, 0.92, 0.36], [0.30, 1.0, 0.14]],
        0.022 * w,
        swatch::BLACK,
    );
    add_round(
        m,
        budget,
        round_bar(
            b.point_at([0.20, 0.70, 0.05]),
            b.point_at([0.80, 0.70, 0.05]),
            0.04 * w,
            8,
        ),
        swatch::DARK_WOOD,
    );
    for x in [[0.20, 0.27], [0.73, 0.80]] {
        tapered_box(
            m,
            budget,
            b,
            [[x[0], 0.56, 0.88], [x[1], 0.66, 0.92]],
            [0.1; 4],
            swatch::YELLOW,
            true,
        );
    }
}

/// A tank hull carrying a faceted turret and one or two long guns.
pub(super) fn tank(p: &Params, site: &Site, b: Box3, budget: &mut Budget, m: &mut Model) {
    if has(p, Feature::Wedge) {
        wedge_tank(p, site, b, budget, m);
        return;
    }
    if has(p, Feature::LongGun) {
        long_gun_tank(p, site, b, budget, m);
        return;
    }
    if let Some(hull) = b.part([0.0, 0.0, 0.0], [1.0, 0.848, 1.0]) {
        hull_to_deck(p, site, hull, budget, m);
    }
    let (paint, trim) = colours(p);
    let mut house = Model::new();
    tapered_box(
        &mut house,
        &mut Budget(u32::MAX),
        b,
        [[0.27, 0.707, 0.35], [0.73, 1.0, 0.68]],
        [0.12, 0.12, 0.18, 0.18],
        paint.darker(0.14),
        true,
    );
    if has(p, Feature::Mark) {
        tank_mark(b, &mut house);
    }
    m.try_add(budget, house);
    if let Some(mantlet) = b.part([0.42, 0.783, 0.64], [0.58, 0.924, 0.72]) {
        add_box(m, budget, mantlet, trim.darker(0.18));
    }
    let twin_gun = has(p, Feature::TwinGun);
    let count = if twin_gun { 2 } else { 1 };
    for index in 0..count {
        let x = if count == 1 {
            0.5
        } else if index == 0 {
            0.35
        } else {
            0.65
        };
        gun_barrel(
            m,
            budget,
            site,
            b,
            [
                [
                    x,
                    if twin_gun { 0.832 } else { 0.859 },
                    if twin_gun { 0.48 } else { 0.55 },
                ],
                [x, if twin_gun { 0.832 } else { 0.859 }, 1.0],
            ],
            if twin_gun {
                0.06 * b.width()
            } else {
                0.045 * b.width()
            },
            if twin_gun { trim.darker(0.4) } else { trim },
        );
    }
}

/// The red bar over the rear slope and roof of the tank turret `house` in the hull box `b`.
fn tank_mark(b: Box3, house: &mut Model) {
    let free = &mut Budget(u32::MAX);
    let vector = |to: [f32; 3], from: [f32; 3]| [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
    let rear_z = |y: f32| 0.35 + 0.18 * (0.68 - 0.35) * (y - 0.707) / (1.0 - 0.707);
    let side_x = |y: f32| 0.27 + 0.12 * (0.73 - 0.27) * (y - 0.707) / (1.0 - 0.707);
    let (y0, y1) = (0.924, 1.0);
    let mark_width = 0.08;
    let reach = 0.003 * b.width();

    // Keep the mark on the rear slope and roof, inset from the beveled outer turret edge.
    let inset = 0.015;
    let rear_origin = b.point_at([side_x(y0) + inset + mark_width, y0, rear_z(y0)]);
    let rear = FaceFrame {
        o: rear_origin,
        u: vector(
            b.point_at([side_x(y0) + inset, y0, rear_z(y0)]),
            rear_origin,
        ),
        v: vector(
            b.point_at([side_x(y1) + inset + mark_width, y1, rear_z(y1)]),
            rear_origin,
        ),
    };
    house.try_decal(free, &rear, reach, &WHOLE, swatch::RED);

    let roof_origin = b.point_at([side_x(y1) + inset + mark_width, y1, rear_z(y1)]);
    let roof = FaceFrame {
        o: roof_origin,
        u: vector(
            b.point_at([side_x(y1) + inset, y1, rear_z(y1)]),
            roof_origin,
        ),
        v: vector(
            b.point_at([side_x(y1) + inset + mark_width, y1, rear_z(y1) + 0.06]),
            roof_origin,
        ),
    };
    house.try_decal(free, &roof, reach, &WHOLE, swatch::RED);
}

/// A tank whose hull stops short of the nose, under a broad two-tier turret with a cupola, a roof
/// gun and a long overhanging main gun.
fn long_gun_tank(p: &Params, site: &Site, b: Box3, budget: &mut Budget, m: &mut Model) {
    let (paint, trim) = colours(p);
    if let Some(hull) = b.part([0.0, 0.0, 0.0], [1.0, 0.562, 0.74]) {
        hull_to_deck(p, site, hull, budget, m);
    }
    let ring = |y: f32, pull: [f32; 2]| cut_ring([0.16, 0.12], [0.84, 0.60], y, 0.30, pull);
    for (rings, ink) in [
        (
            [ring(0.54, [0.04, 0.04]), ring(0.66, [0.0, 0.0])],
            paint.darker(0.28),
        ),
        (
            [ring(0.66, [0.0, 0.0]), ring(0.86, [0.16, 0.14])],
            paint.darker(0.08),
        ),
    ] {
        if let Some(part) = slab(b, &rings) {
            add(m, budget, part, ink);
        }
    }
    let cupola = |y: f32, pull: f32| cut_ring([0.30, 0.18], [0.52, 0.32], y, 0.30, [pull, pull]);
    if let Some(part) = slab(b, &[cupola(0.86, 0.0), cupola(0.93, 0.12)]) {
        add(m, budget, part, paint.lighter(0.08));
    }
    share_bar(
        m,
        budget,
        site,
        b,
        [[0.60, 0.86, 0.30], [0.60, 0.98, 0.30]],
        0.018 * b.width(),
        swatch::BLACK,
    );
    share_bar(
        m,
        budget,
        site,
        b,
        [[0.60, 0.98, 0.24], [0.60, 0.98, 0.54]],
        0.024 * b.width(),
        swatch::BLACK,
    );
    if let Some(mantlet) = b.part([0.40, 0.66, 0.56], [0.60, 0.80, 0.63]) {
        add_box(m, budget, mantlet, trim.darker(0.30));
    }
    gun_barrel(
        m,
        budget,
        site,
        b,
        [[0.5, 0.73, 0.60], [0.5, 0.73, 1.0]],
        0.038 * b.width(),
        trim.lighter(0.06),
    );
}

/// A standalone turret on its ring, with a small hatch and a gun in trim.
pub(super) fn turret(p: &Params, site: &Site, b: Box3, budget: &mut Budget, m: &mut Model) {
    let (paint, trim) = colours(p);
    let ring_y = at(b, 1, 0.0);
    let ring = solid::tube(
        &[
            ([at(b, 0, 0.5), ring_y, at(b, 2, 0.351)], 0.422 * b.width()),
            (
                [at(b, 0, 0.5), ring_y + 0.181 * b.height(), at(b, 2, 0.351)],
                0.422 * b.width(),
            ),
        ],
        site.detail().facets,
        0.0,
    );
    add(m, budget, ring, swatch::BLACK);
    let mut house = Model::new();
    let free = &mut Budget(u32::MAX);
    tapered_box(
        &mut house,
        free,
        b,
        [[0.0, 0.128, 0.0], [1.0, 1.0, 0.689]],
        [0.16, 0.16, 0.15, 0.15],
        paint,
        true,
    );
    if has(p, Feature::Mark) {
        let rear_z = |y: f32| 0.103 * (y - 0.128) / 0.872;
        let point = |x: f32, y: f32| b.point_at([x, y, rear_z(y)]);
        let (x0, x1, y0, y1) = (0.375, 0.625, 0.383, 0.766);
        let origin = point(x0, y1);
        let across = point(x1, y1);
        let down = point(x0, y0);
        let face = FaceFrame {
            o: origin,
            u: span(origin, across),
            v: span(origin, down),
        };
        house.try_decal(free, &face, 0.003 * b.width(), &WHOLE, swatch::RED);
    }
    {
        // The hatch, painted on the roof.
        let origin = b.point_at([0.328, 1.0, 0.257]);
        let across = b.point_at([0.672, 1.0, 0.257]);
        let along = b.point_at([0.328, 1.0, 0.486]);
        let hatch = FaceFrame {
            o: origin,
            u: span(origin, along),
            v: span(origin, across),
        };
        house.try_decal(
            free,
            &hatch,
            0.01 * b.height(),
            &WHOLE,
            swatch::OCHRE.darker(0.2),
        );
    }
    m.try_add(budget, house);
    if let Some(mantlet) = b.part([0.328, 0.383, 0.608], [0.672, 0.681, 0.716]) {
        add_box(m, budget, mantlet, trim.darker(0.12));
    }
    gun_barrel(
        m,
        budget,
        site,
        b,
        [[0.5, 0.532, 0.662], [0.5, 0.532, 1.0]],
        0.047 * b.width(),
        trim,
    );
}

/// A low tracked personnel carrier, with an optional cupola turret.
pub(super) fn apc(p: &Params, site: &Site, b: Box3, budget: &mut Budget, m: &mut Model) {
    let (paint, trim) = colours(p);
    let brown_apc = p.paint == Paint::Brown;
    let paint = if brown_apc {
        Colour::rgb(120, 78, 48)
    } else {
        paint
    };
    let track_paint = if brown_apc {
        // Keep the low APC's tracks brown; the shared palette darkens them to olive.
        Colour::rgb(48, 32, 24)
    } else {
        paint.darker(0.42)
    };
    // The track top and each section's `[y0, belt, y1]`: a casemate and a turret reach above the
    // hull, a roof gun less, and a bare hull's cupola hardly at all.
    let (track_top, heights) = if has(p, Feature::Casemate) {
        // A casemate sits on a lower hull, so it stands clear of the deck.
        (
            0.36,
            [
                [0.245, 0.434, 0.525],
                [0.21, 0.462, 0.56],
                [0.21, 0.462, 0.56],
                [0.266, 0.42, 0.504],
            ],
        )
    } else if has(p, Feature::Turret) {
        (
            0.46,
            [
                [0.35, 0.62, 0.75],
                [0.30, 0.66, 0.80],
                [0.30, 0.66, 0.80],
                [0.38, 0.60, 0.72],
            ],
        )
    } else if has(p, Feature::RoofGun) {
        (
            0.489,
            [
                [0.372, 0.66, 0.798],
                [0.319, 0.702, 0.851],
                [0.319, 0.702, 0.851],
                [0.404, 0.638, 0.766],
            ],
        )
    } else {
        (
            0.548,
            [
                [0.417, 0.738, 0.893],
                [0.357, 0.786, 0.952],
                [0.357, 0.786, 0.952],
                [0.452, 0.714, 0.857],
            ],
        )
    };
    for (lo, hi, outer) in [
        ([0.0, 0.0, 0.01], [0.24, track_top, 0.99], Side::W),
        ([0.76, 0.0, 0.01], [1.0, track_top, 0.99], Side::E),
    ] {
        if let Some(track) = b.part(lo, hi) {
            m.try_add(
                budget,
                wheel::track_run(track, 5, outer, track_paint, swatch::BLACK),
            );
        }
    }
    // `[at, bottom, shoulder, top]` of each section.
    let plan = [
        [0.0, 0.72, 0.92, 0.76],
        [0.12, 0.94, 1.0, 0.90],
        [0.80, 0.94, 1.0, 0.90],
        [1.0, 0.70, 0.88, 0.74],
    ];
    let sections: Vec<Section> = plan
        .into_iter()
        .zip(heights)
        .map(|([at, bottom, shoulder, top], [y0, belt, y1])| Section {
            at,
            y0,
            belt,
            y1,
            bottom,
            shoulder,
            top,
        })
        .collect();
    m.try_add(budget, body::body(b, &sections, paint));
    if has(p, Feature::Casemate) {
        casemate(p, site, b, budget, m);
    } else if has(p, Feature::Turret) {
        tapered_box(
            m,
            budget,
            b,
            [[0.34, 0.74, 0.38], [0.66, 0.96, 0.68]],
            [0.20, 0.20, 0.12, 0.12],
            trim.darker(0.38),
            true,
        );
        if let Some(hatch) = b.part([0.45, 0.94, 0.46], [0.55, 0.98, 0.58]) {
            add_box(m, budget, hatch, trim.darker(0.48));
        }
        gun_barrel(
            m,
            budget,
            site,
            b,
            [[0.5, 0.86, 0.62], [0.5, 0.86, 0.94]],
            0.028 * b.width(),
            trim.darker(0.24),
        );
    } else if has(p, Feature::RoofGun) {
        let radius = 0.16 * b.width();
        let centre = b.point_at([0.5, 0.0, 0.55]);
        let (low, high) = (at(b, 1, 0.851), at(b, 1, 0.926));
        let ring = |y: f32| -> Vec<[f32; 3]> {
            (0..8)
                .map(|k| {
                    let angle = std::f32::consts::TAU * (k as f32 + 0.5) / 8.0;
                    [
                        centre[0] + radius * angle.cos(),
                        y,
                        centre[2] + radius * angle.sin(),
                    ]
                })
                .collect()
        };
        if let Ok(cupola) = Solid::loft(&[ring(low), ring(high)], Caps::Both, SideShading::Faceted)
        {
            add(
                m,
                budget,
                cupola,
                if brown_apc {
                    paint.darker(0.22)
                } else {
                    trim.darker(0.15)
                },
            );
        }
        roof_gun_parts(
            m,
            budget,
            site,
            b,
            [[0.44, 0.926, 0.48], [0.56, 0.989, 0.62]],
            [0.973, 0.55, 0.85],
            [0.02 * b.width(), 0.021 * b.width()],
        );
    } else if let Some(cupola) = b.part([0.40, 0.905, 0.42], [0.60, 1.0, 0.58]) {
        add_box(
            m,
            budget,
            cupola,
            if brown_apc {
                paint.darker(0.22)
            } else {
                trim.darker(0.15)
            },
        );
    }
}

/// The tracked twin-gun carrier: a sloped hull, tracks, an eight-sided turret with two thick
/// raised barrels, and a radar dish at the tail when `radar` asks for one.
fn twin_gun(p: &Params, site: &Site, b: Box3, budget: &mut Budget, m: &mut Model) {
    let (paint, _) = colours(p);
    let dark = paint.darker(0.12);
    let hull = [
        Section {
            at: 0.0,
            y0: 0.16,
            belt: 0.30,
            y1: 0.40,
            bottom: 0.45,
            shoulder: 0.86,
            top: 0.72,
        },
        Section {
            at: 0.08,
            y0: 0.10,
            belt: 0.30,
            y1: 0.45,
            bottom: 0.5,
            shoulder: 1.0,
            top: 0.84,
        },
        Section {
            at: 0.72,
            y0: 0.10,
            belt: 0.30,
            y1: 0.45,
            bottom: 0.5,
            shoulder: 1.0,
            top: 0.84,
        },
        Section {
            at: 0.86,
            y0: 0.22,
            belt: 0.27,
            y1: 0.31,
            bottom: 0.45,
            shoulder: 0.80,
            top: 0.70,
        },
    ];
    m.try_add(budget, body::body(b, &hull, dark));
    for (lo, hi, outer) in [
        ([0.0, 0.0, 0.02], [0.23, 0.32, 0.84], Side::W),
        ([0.77, 0.0, 0.02], [1.0, 0.32, 0.84], Side::E),
    ] {
        if let Some(track) = b.part(lo, hi) {
            m.try_add(
                budget,
                wheel::track_run(track, 7, outer, swatch::TYRE, swatch::GREY.darker(0.4)),
            );
        }
    }
    let turret = [
        cut_ring([0.09, 0.08], [0.91, 0.68], 0.45, 0.22, [0.0; 2]),
        cut_ring([0.09, 0.08], [0.91, 0.68], 0.60, 0.22, [0.12, 0.09]),
    ];
    if let Some(turret) = slab(b, &turret) {
        add(m, budget, turret, paint.lighter(0.05));
    }
    let mantlet = [
        cut_ring([0.36, 0.38], [0.64, 0.52], 0.60, 0.3, [0.0; 2]),
        cut_ring([0.36, 0.38], [0.64, 0.52], 0.65, 0.3, [0.12, 0.12]),
    ];
    if let Some(mantlet) = slab(b, &mantlet) {
        add(m, budget, mantlet, paint.darker(0.2));
    }
    let w = b.width();
    let gun = swatch::NAVY_GREY.darker(0.3);
    for x in [0.24, 0.76] {
        tapered_box(
            m,
            budget,
            b,
            [[x - 0.10, 0.40, 0.60], [x + 0.10, 0.58, 0.74]],
            [0.15, 0.15, 0.1, 0.4],
            paint.darker(0.25),
            true,
        );
        let tail = b.point_at([x, 0.50, 0.64]);
        let muzzle = b.point_at([x, 0.71, 0.99]);
        add_round(m, budget, round_bar(tail, muzzle, 0.0375 * w, 12), gun);
        let jacket_end = b.point_at([x, 0.59, 0.79]);
        add_round(
            m,
            budget,
            round_bar(tail, jacket_end, 0.0567 * w, 12),
            gun.lighter(0.1),
        );
        let collar_start = b.point_at([x, 0.692, 0.96]);
        let collar_end = b.point_at([x, 0.716, 1.0]);
        add_round(
            m,
            budget,
            round_bar(collar_start, collar_end, 0.05 * w, 12),
            swatch::BLACK,
        );
    }
    if has(p, Feature::Radar) {
        share_rod(
            m,
            budget,
            site,
            b,
            [[0.5, 0.58, 0.14], [0.5, 0.82, 0.14]],
            0.025 * w,
            swatch::BLACK,
        );
        dish(
            m,
            budget,
            b.point_at([0.5, 0.83, 0.13]),
            0.164 * b.height(),
            20.0,
            12,
            swatch::GREY.lighter(0.2),
        );
    }
    for x in [[0.14, 0.24], [0.76, 0.86]] {
        tapered_box(
            m,
            budget,
            b,
            [[x[0], 0.33, 0.78], [x[1], 0.39, 0.82]],
            [0.1; 4],
            swatch::YELLOW,
            true,
        );
    }
}

/// A tracked self-propelled howitzer with an open mount, raised barrel and rear spade.
pub(super) fn sp_gun(p: &Params, site: &Site, b: Box3, budget: &mut Budget, m: &mut Model) {
    if has(p, Feature::TwinGun) {
        twin_gun(p, site, b, budget, m);
        return;
    }
    let (paint, trim) = colours(p);
    for (lo, hi, outer) in [
        ([0.0, 0.0, 0.14], [0.24, 0.38, 1.0], Side::W),
        ([0.76, 0.0, 0.14], [1.0, 0.38, 1.0], Side::E),
    ] {
        if let Some(track) = b.part(lo, hi) {
            m.try_add(
                budget,
                rounded_track(
                    track,
                    5,
                    outer,
                    swatch::BLACK.lighter(0.08),
                    swatch::OLIVE_DRAB,
                ),
            );
        }
    }
    tapered_box(
        m,
        budget,
        b,
        [[0.18, 0.26, 0.16], [0.82, 0.43, 0.92]],
        [0.14, 0.14, 0.20, 0.22],
        paint,
        true,
    );
    // An open cradle: two slim trunnion posts carry the gun above the low hull.
    for [x0, x1] in [[0.34, 0.42], [0.58, 0.66]] {
        tapered_box(
            m,
            budget,
            b,
            [[x0, 0.43, 0.40], [x1, 0.72, 0.56]],
            [0.0, 0.0, 0.0, 0.45],
            paint.darker(0.24),
            true,
        );
    }
    if let Some(breech) = b.part([0.44, 0.56, 0.34], [0.56, 0.68, 0.52]) {
        add_box(m, budget, breech, trim.darker(0.15));
    }
    gun_barrel(
        m,
        budget,
        site,
        b,
        [[0.5, 0.62, 0.40], [0.5, 0.98, 1.0]],
        0.045 * b.width(),
        trim,
    );
    for x in [0.28, 0.72] {
        share_rod(
            m,
            budget,
            site,
            b,
            [[x, 0.54, 0.36], [x, 0.30, 0.10]],
            0.025 * b.width(),
            trim.darker(0.38),
        );
    }
    if let Some(spade) = b.part([0.12, 0.04, 0.0], [0.88, 0.44, 0.20]) {
        add_box(m, budget, spade, trim.darker(0.10));
    }
}

/// A field gun on two wheels and a split trail, with an optional shield.
pub(super) fn towed_gun(p: &Params, site: &Site, b: Box3, budget: &mut Budget, m: &mut Model) {
    let (paint, trim) = colours(p);
    let rod_radius = 0.049 * b.width().min(b.height());
    let wheel = Wheel::for_detail(0.29 * b.height(), 0.181 * b.width(), 0.52, site.detail());
    // The wheels stand at the box's sides, a little behind the middle.
    m.try_add(
        budget,
        wheel::axle(b, 0.40, wheel, swatch::TYRE, trim.darker(0.18)),
    );
    // Two brackets hang the carriage on the axle.
    let axle = wheel.drop() / b.height();
    for [x0, x1] in [[0.40, 0.46], [0.54, 0.60]] {
        if let Some(bracket) = b.part([x0, axle, 0.385], [x1, 0.435, 0.415]) {
            add_box(m, budget, bracket, trim.darker(0.28));
        }
    }
    if let Some(carriage) = b.part([0.222, 0.435, 0.28], [0.778, 0.597, 0.63]) {
        add_box(m, budget, carriage, trim.darker(0.18));
    }
    for x in [0.319, 0.681] {
        share_rod(
            m,
            budget,
            site,
            b,
            [[x, 0.484, 0.35], [x, 0.194, 0.02]],
            rod_radius,
            trim,
        );
    }
    if let Some(cradle) = b.part([0.292, 0.565, 0.38], [0.708, 0.758, 0.61]) {
        add_box(m, budget, cradle, trim.darker(0.15));
    }
    gun_barrel(
        m,
        budget,
        site,
        b,
        [[0.5, 0.677, 0.55], [0.5, 0.935, 0.98]],
        rod_radius,
        if p.paint == Paint::Tan {
            paint.darker(0.28)
        } else {
            trim
        },
    );
    if has(p, Feature::Shield) {
        // One wide shield over the breech, its front face sloped back.
        tapered_box(
            m,
            budget,
            b,
            [[0.139, 0.532, 0.44], [0.861, 1.0, 0.55]],
            [0.16, 0.16, 0.0, 0.32],
            paint.darker(0.2),
            true,
        );
    }
}

/// An older cannon with a thick breech, solid dark wheels and wooden trail.
pub(super) fn cannon(p: &Params, site: &Site, b: Box3, budget: &mut Budget, m: &mut Model) {
    let (paint, trim) = colours(p);
    let wheel = Wheel::for_detail(0.38 * b.height(), 0.11 * b.width(), 0.48, site.detail());
    let axle = wheel.drop() / b.height();
    let y = at(b, 1, axle);
    let z = at(b, 2, 0.38);
    let inset = wheel.width / 2.0 + 0.03 * wheel.radius;
    for (x, side) in [(b.min()[0] + inset, Side::W), (b.max()[0] - inset, Side::E)] {
        let centre = [x, y, z];
        m.try_add(
            budget,
            wheel::wheel(centre, wheel, side, swatch::BLACK, trim.darker(0.62)),
        );
    }
    share_rod(
        m,
        budget,
        site,
        b,
        [[0.0, axle, 0.38], [1.0, axle, 0.38]],
        0.04 * b.width(),
        trim.darker(0.18),
    );
    if let Some(carriage) = b.part([0.34, 0.351, 0.28], [0.66, 0.702, 0.62]) {
        add_box(m, budget, carriage, trim);
    }
    for x in [0.40, 0.60] {
        share_rod(
            m,
            budget,
            site,
            b,
            [[x, 0.439, 0.38], [x, 0.123, 0.03]],
            0.04 * b.width(),
            trim,
        );
    }
    if let Some(breech) = b.part([0.40, 0.684, 0.37], [0.60, 1.0, 0.55]) {
        add_box(m, budget, breech, paint);
    }
    gun_barrel(
        m,
        budget,
        site,
        b,
        [[0.5, 0.86, 0.52], [0.5, 0.912, 0.98]],
        0.05 * b.width(),
        paint,
    );
}

/// The dusty mauve-brown of a fortress gun's base plate and crew booth.
const PLATE: Colour = Colour::rgb(98, 78, 72);

/// A stationary fortress gun: a broad base plate, a trunnion pedestal, a long slender elevated
/// barrel and a small crew booth at the rear.
pub(super) fn emplaced_gun(p: &Params, site: &Site, b: Box3, budget: &mut Budget, m: &mut Model) {
    let (paint, _) = colours(p);
    if let Some(plate) = b.part([0.0, 0.0, 0.0], [1.0, 0.04, 1.0]) {
        add_box(m, budget, plate, PLATE);
    }
    tapered_box(
        m,
        budget,
        b,
        [[0.30, 0.04, 0.22], [0.70, 0.40, 0.62]],
        [0.12, 0.12, 0.0, 0.50],
        paint.darker(0.15),
        true,
    );
    if let Some(breech) = b.part([0.36, 0.34, 0.18], [0.64, 0.56, 0.44]) {
        add_box(m, budget, breech, paint.darker(0.25));
    }
    share_rod(
        m,
        budget,
        site,
        b,
        [[0.5, 0.45, 0.30], [0.5, 0.98, 0.98]],
        0.032 * b.height(),
        paint,
    );
    gun_barrel(
        m,
        budget,
        site,
        b,
        [[0.5, 0.72, 0.64], [0.5, 1.0, 1.0]],
        0.024 * b.height(),
        paint.darker(0.35),
    );
    if let Some(booth) = b.part([0.70, 0.04, 0.04], [0.96, 0.46, 0.26]) {
        add_box(m, budget, booth, PLATE.darker(0.10));
    }
}

/// The charred black of a catapult's iron-shod frame; the shared black reads blue at sheet scale.
const IRON: Colour = Colour::rgb(24, 22, 20);

/// A medieval catapult's carriage: a low frame on two axles, carrying a wooden cradle
/// of two braced posts and a rear windlass roller.
pub(super) fn catapult_base(p: &Params, site: &Site, b: Box3, budget: &mut Budget, m: &mut Model) {
    let (frame, wood) = colours(p);
    let frame = if p.paint == Paint::Black { IRON } else { frame };
    let wheel = Wheel::for_detail(0.30 * b.height(), 0.11 * b.width(), 0.5, site.detail());
    for z in [0.17, 0.83] {
        m.try_add(budget, wheel::axle(b, z, wheel, wood.darker(0.38), wood));
    }
    if let Some(deck) = b.part([0.20, 0.22, 0.02], [0.80, 0.34, 0.84]) {
        add_box(m, budget, deck, frame);
    }
    if let Some(seat) = b.part([0.24, 0.34, 0.50], [0.76, 0.44, 0.66]) {
        add_box(m, budget, seat, wood.darker(0.10));
    }
    // A draw pole stands out ahead of the deck, and two low side rails run along it.
    share_rod(
        m,
        budget,
        site,
        b,
        [[0.5, 0.28, 0.80], [0.5, 0.30, 1.0]],
        0.03 * b.height(),
        wood.darker(0.20),
    );
    for x in [0.20, 0.80] {
        if let Some(rail) = b.part([x - 0.03, 0.34, 0.02], [x + 0.03, 0.40, 0.84]) {
            add_box(m, budget, rail, wood.darker(0.35));
        }
    }
    for (lo, hi) in [(0.22, 0.38), (0.62, 0.78)] {
        tapered_box(
            m,
            budget,
            b,
            [[lo, 0.34, 0.50], [hi, 1.0, 0.66]],
            [0.10, 0.10, 0.0, 0.20],
            wood,
            true,
        );
        tapered_box(
            m,
            budget,
            b,
            [[lo + 0.02, 0.34, 0.28], [hi - 0.02, 0.78, 0.50]],
            [0.0, 0.0, 1.0, 0.0],
            wood.darker(0.25),
            true,
        );
    }
    share_rod(
        m,
        budget,
        site,
        b,
        [[0.22, 0.56, 0.22], [0.78, 0.56, 0.22]],
        0.07 * b.height(),
        wood.darker(0.30),
    );
}

/// A medieval catapult's throwing arm: a tapering plank with a raised pivot block, an open basket
/// at the nose and a dark counterweight at the tail.
pub(super) fn catapult_arm(p: &Params, _site: &Site, b: Box3, budget: &mut Budget, m: &mut Model) {
    let (wood, bucket) = colours(p);
    let bucket = if p.trim == Some(Paint::Black) {
        IRON
    } else {
        bucket
    };
    tapered_box(
        m,
        budget,
        b,
        [[0.08, 0.105, 0.0], [0.92, 0.611, 0.84]],
        [0.12, 0.12, 0.0, 0.0],
        wood,
        true,
    );
    tapered_box(
        m,
        budget,
        b,
        [[0.30, 0.611, 0.40], [0.70, 0.968, 0.64]],
        [0.18, 0.18, 0.18, 0.18],
        wood.darker(0.20),
        true,
    );
    // An open basket at the nose: a floor, two low side walls and a tall back wall, with a dark
    // counterweight block at the tail.
    let basket = wood.darker(0.30);
    for (lo, hi, colour) in [
        ([0.0, 0.084, 0.76], [1.0, 0.232, 1.0], basket),
        ([0.0, 0.232, 0.78], [0.10, 0.653, 1.0], basket.lighter(0.06)),
        ([0.90, 0.232, 0.78], [1.0, 0.653, 1.0], basket.lighter(0.06)),
        ([0.10, 0.232, 0.80], [0.90, 1.0, 0.88], basket.darker(0.10)),
        ([0.12, 0.0, 0.04], [0.88, 0.842, 0.12], bucket),
    ] {
        if let Some(part) = b.part(lo, hi) {
            add_box(m, budget, part, colour);
        }
    }
}

/// A tracked launcher vehicle with a small cab and a six-cell rack raised toward its nose.
pub(super) fn tracked_launcher(
    p: &Params,
    site: &Site,
    b: Box3,
    budget: &mut Budget,
    m: &mut Model,
) {
    let (paint, _) = colours(p);
    for (lo, hi, outer) in [
        ([0.0, 0.0, 0.0], [0.24, 0.268, 1.0], Side::W),
        ([0.76, 0.0, 0.0], [1.0, 0.268, 1.0], Side::E),
    ] {
        if let Some(track) = b.part(lo, hi) {
            m.try_add(
                budget,
                wheel::track_run(track, 6, outer, paint.darker(0.40), swatch::BLACK),
            );
        }
    }
    // The camouflage keeps to the launcher and lower hull; the cab side windows stay clear.
    let (x0, x1) = (at(b, 0, 0.15), at(b, 0, 0.85));
    let len = 0.511 * b.length();
    let thick = 0.17 * b.height();
    let rack_panels = [
        Panel {
            plane: x1,
            outward: 1.0,
            up: false,
            along: [0.08 * len, 0.84 * len],
            span: [0.08 * thick, 0.92 * thick],
            cols: 4,
            rows: 2,
        },
        Panel {
            plane: x0,
            outward: -1.0,
            up: false,
            along: [0.08 * len, 0.84 * len],
            span: [0.08 * thick, 0.92 * thick],
            cols: 4,
            rows: 2,
        },
        Panel {
            plane: thick,
            outward: 1.0,
            up: true,
            along: [0.08 * len, 0.84 * len],
            span: [x0, x0 + 0.13 * (x1 - x0)],
            cols: 3,
            rows: 1,
        },
        Panel {
            plane: thick,
            outward: 1.0,
            up: true,
            along: [0.08 * len, 0.84 * len],
            span: [x1 - 0.13 * (x1 - x0), x1],
            cols: 3,
            rows: 1,
        },
    ];
    let hull_panels = [(0.835, 1.0), (0.165, -1.0)].map(|(x, outward)| Panel {
        plane: at(b, 0, x),
        outward,
        up: false,
        along: [at(b, 2, 0.30), at(b, 2, 0.68)],
        span: [at(b, 1, 0.268), at(b, 1, 0.319)],
        cols: 3,
        rows: 1,
    });
    let (rack_slabs, hull_slabs) = if has(p, Feature::Camo) {
        let mut rng = site.rng("camo");
        (
            camo_slabs(&rack_panels, &mut rng),
            camo_slabs(&hull_panels, &mut rng),
        )
    } else {
        (Vec::new(), Vec::new())
    };
    if let Some(hull) = b.part([0.16, 0.14, 0.02], [0.84, 0.389, 0.98]) {
        let sections = [
            Section {
                at: 0.0,
                y0: 0.35,
                belt: 0.55,
                y1: 0.60,
                bottom: 0.76,
                shoulder: 0.94,
                top: 0.78,
            },
            Section {
                at: 0.16,
                y0: 0.28,
                belt: 0.72,
                y1: 0.79,
                bottom: 0.94,
                shoulder: 1.0,
                top: 0.92,
            },
            Section {
                at: 0.82,
                y0: 0.28,
                belt: 0.72,
                y1: 0.79,
                bottom: 0.94,
                shoulder: 1.0,
                top: 0.92,
            },
            Section {
                at: 1.0,
                y0: 0.38,
                belt: 0.60,
                y1: 0.68,
                bottom: 0.72,
                shoulder: 0.90,
                top: 0.72,
            },
        ];
        let mut shell = body::body(hull, &sections, paint);
        for slab in &hull_slabs {
            slab.lay(
                &hull_panels,
                &mut shell,
                &mut Budget(u32::MAX),
                0.006 * b.width(),
            );
        }
        m.try_add(budget, shell);
    }
    if let Some(cab) = b.part([0.18, 0.319, 0.77], [0.82, 0.522, 0.98]) {
        m.try_add(budget, body::cab(cab, 0.28, paint, swatch::ROCK));
    }
    let pivot = b.point_at([0.5, 0.306, 0.24]);
    let hinge = Frame::rotate_deg(Axis::X, -21.7).then(Frame::translate(pivot));
    let Ok(rack_box) = Box3::try_new([x0, 0.0, 0.0], [x1, thick, len]) else {
        return;
    };
    let mut rack = Model::new();
    rack.add(Solid::box_(rack_box), paint, Look::Flat);
    let free = &mut Budget(u32::MAX);
    for slab in &rack_slabs {
        slab.lay(&rack_panels, &mut rack, free, 0.005 * b.width());
    }
    // The six cell ends, painted on the rack's free end.
    let end = FaceFrame {
        o: [0.0, 0.0, len],
        u: [1.0, 0.0, 0.0],
        v: [0.0, 1.0, 0.0],
    };
    let sides = site.detail().facets;
    let radius = 0.028 * b.width();
    for x_share in [0.31, 0.50, 0.69] {
        for y_share in [0.27, 0.73] {
            let (x, y) = (at(b, 0, x_share), y_share * thick);
            let ring: Vec<[f32; 2]> = (0..sides)
                .map(|k| {
                    let angle = std::f32::consts::TAU * (k as f32 + 0.5) / sides as f32;
                    [x + radius * angle.cos(), y + radius * angle.sin()]
                })
                .collect();
            rack.try_decal(free, &end, 0.01 * len, &ring, swatch::BLACK);
        }
    }
    m.try_add(budget, rack.apply(hinge));
}

/// A [`solid::rod`] of `sides` corners whose sides shade smoothly and whose ends stay flat.
pub(super) fn round_bar(a: [f32; 3], b: [f32; 3], radius: f32, sides: usize) -> Solid {
    let mut bar = solid::rod(a, b, radius, sides);
    for face in bar.faces.iter_mut().take(2 * sides) {
        face.smooth = true;
    }
    bar
}

/// A faceted loft through `rings` of `[x, y, z]` shares of `b`, capped, their corners in the same
/// order.
pub(super) fn slab(b: Box3, rings: &[Vec<[f32; 3]>]) -> Option<Solid> {
    let rings: Vec<Vec<[f32; 3]>> = rings
        .iter()
        .map(|ring| ring.iter().map(|&p| b.point_at(p)).collect())
        .collect();
    Solid::loft(&rings, Caps::Both, SideShading::Faceted).ok()
}

/// The eight-cornered plan of a flat slab from `lo` to `hi` at height `y`, each corner cut by
/// `cut` of the plan and the whole pulled in by `pull` (`[x, z]` shares of the plan).
pub(super) fn cut_ring(
    lo: [f32; 2],
    hi: [f32; 2],
    y: f32,
    cut: f32,
    pull: [f32; 2],
) -> Vec<[f32; 3]> {
    [
        [cut, 0.0],
        [1.0 - cut, 0.0],
        [1.0, cut],
        [1.0, 1.0 - cut],
        [1.0 - cut, 1.0],
        [cut, 1.0],
        [0.0, 1.0 - cut],
        [0.0, cut],
    ]
    .map(|[u, w]| {
        let u = pull[0] + u * (1.0 - 2.0 * pull[0]);
        let w = pull[1] + w * (1.0 - 2.0 * pull[1]);
        [lo[0] + u * (hi[0] - lo[0]), y, lo[1] + w * (hi[1] - lo[1])]
    })
    .to_vec()
}

/// Adds a dish of `radius` metres at `centre`, tilted `tilt` degrees above level and facing
/// toward `+z`, with a hub closing its open back and a dark horn.
fn dish(
    m: &mut Model,
    budget: &mut Budget,
    centre: [f32; 3],
    radius: f32,
    tilt: f32,
    sides: usize,
    colour: Colour,
) {
    let turn = |s: Solid| s.rotate_deg(Axis::X, 90.0 - tilt).translate(centre);
    let dish = solid::tube(
        &[
            ([0.0, 0.0, 0.0], 0.35 * radius),
            ([0.0, 0.22 * radius, 0.0], 0.8 * radius),
            ([0.0, 0.34 * radius, 0.0], radius),
        ],
        sides,
        0.0,
    );
    add_round(m, budget, turn(dish), colour);
    // The tube is open at the bottom, so a hub closes the dish's back.
    let hub = solid::rod(
        [0.0, 0.0, 0.0],
        [0.0, 0.08 * radius, 0.0],
        0.4 * radius,
        sides,
    );
    add(m, budget, turn(hub), swatch::GREY.darker(0.2));
    let horn = solid::rod(
        [0.0, 0.3 * radius, 0.0],
        [0.0, 0.8 * radius, 0.0],
        0.08 * radius,
        4,
    );
    add(m, budget, turn(horn), swatch::BLACK);
}

/// The anti-air vehicle: a low sloped hull, a wide many-sided turret, four slim raised barrels
/// two over two, a radar dish on a post behind them and tracks. At a small budget it draws a
/// sloped running-gear band instead of tracks, four-sided barrels and a six-sided dish, and the
/// farthest tier draws one barrel pair.
pub(super) fn aa_tank(p: &Params, site: &Site, b: Box3, budget: &mut Budget, m: &mut Model) {
    let far = budget.left() < 500;
    let farthest = budget.left() < 250;
    let (paint, _) = colours(p);
    let section = |at, y: [f32; 3], half: [f32; 3]| Section {
        at,
        y0: y[0],
        belt: y[1],
        y1: y[2],
        bottom: half[0],
        shoulder: half[1],
        top: half[2],
    };
    let hull = [
        section(0.0, [0.17, 0.27, 0.36], [0.42, 0.70, 0.60]),
        section(0.10, [0.09, 0.27, 0.41], [0.50, 0.96, 0.80]),
        section(0.76, [0.09, 0.27, 0.41], [0.50, 0.96, 0.80]),
        section(1.0, [0.20, 0.25, 0.28], [0.42, 0.70, 0.62]),
    ];
    m.try_add(budget, body::body(b, &hull, paint.darker(0.1)));
    if far {
        // The running gear as one dark sloped band under the hull.
        let gear = [
            section(0.02, [0.12, 0.20, 0.26], [0.86, 0.94, 0.90]),
            section(0.14, [0.0, 0.18, 0.26], [0.90, 1.0, 0.94]),
            section(0.86, [0.0, 0.18, 0.26], [0.90, 1.0, 0.94]),
            section(0.98, [0.12, 0.20, 0.26], [0.86, 0.94, 0.90]),
        ];
        m.try_add(budget, body::body(b, &gear, swatch::TYRE.lighter(0.08)));
    }

    // The turret: wide, low and eight-sided, over most of the hull.
    let turret = [
        cut_ring([0.10, 0.10], [0.90, 0.66], 0.41, 0.24, [0.0, 0.0]),
        cut_ring([0.10, 0.10], [0.90, 0.66], 0.60, 0.24, [0.13, 0.11]),
    ];
    if let Some(turret) = slab(b, &turret) {
        add(m, budget, turret, paint.lighter(0.12));
    }

    // Four barrels, two over two, each with a cooling jacket and a muzzle collar.
    let gun = swatch::NAVY_GREY.darker(0.35);
    let w = b.width();
    let pairs: &[(f32, f32)] = if farthest {
        &[(0.0, 0.0)]
    } else {
        &[(0.0, 0.0), (0.12, -0.035)]
    };
    let sides = if far { 4 } else { 8 };
    let radius_share = if farthest { 0.045 } else { 0.022 };
    let barrels = pairs
        .iter()
        .flat_map(|&(up, back)| [0.33, 0.67].map(|x| (x, up, back)));
    for (x, up, back) in barrels.clone() {
        let along = |t: f32| b.point_at([x, 0.46 + up + 0.38 * t, 0.54 + back + 0.445 * t]);
        add_round(
            m,
            budget,
            round_bar(along(0.0), along(1.0), radius_share * w, sides),
            gun,
        );
    }

    // The radar dish on its post at the turret's tail; the farthest tier's, with no other part
    // as high, rises until its rim tops the box.
    let rise = if farthest { 0.06 } else { 0.0 };
    add(
        m,
        budget,
        solid::rod(
            b.point_at([0.5, 0.56, 0.20]),
            b.point_at([0.5, 0.78 + rise, 0.20]),
            0.03 * w,
            4,
        ),
        paint.darker(0.35),
    );
    let radius = 0.155 * b.height();
    let dish_sides = if far { 6 } else { site.detail().facets.max(12) };
    dish(
        m,
        budget,
        b.point_at([0.5, 0.80 + rise, 0.19]),
        radius,
        25.0,
        dish_sides,
        swatch::GREY.lighter(0.25),
    );
    if far {
        return;
    }

    for (lo, hi, outer) in [
        ([0.0, 0.0, 0.03], [0.25, 0.31, 0.97], Side::W),
        ([0.75, 0.0, 0.03], [1.0, 0.31, 0.97], Side::E),
    ] {
        if let Some(track) = b.part(lo, hi) {
            m.try_add(
                budget,
                rounded_track(
                    track,
                    6,
                    outer,
                    swatch::TYRE.lighter(0.08),
                    paint.darker(0.3),
                ),
            );
        }
    }

    // The gun cradle: two cheeks and a sloped block between the pairs.
    for x in [[0.20, 0.28], [0.72, 0.80]] {
        tapered_box(
            m,
            budget,
            b,
            [[x[0], 0.42, 0.48], [x[1], 0.72, 0.66]],
            [0.0, 0.0, 0.25, 0.35],
            paint.darker(0.2),
            true,
        );
    }
    tapered_box(
        m,
        budget,
        b,
        [[0.41, 0.42, 0.48], [0.59, 0.68, 0.67]],
        [0.15, 0.15, 0.1, 0.55],
        paint.darker(0.12),
        true,
    );
    for (x, up, back) in barrels {
        let along = |t: f32| b.point_at([x, 0.46 + up + 0.38 * t, 0.54 + back + 0.445 * t]);
        add_round(
            m,
            budget,
            round_bar(along(0.0), along(0.45), 0.037 * w, 8),
            gun.lighter(0.12),
        );
        add_round(
            m,
            budget,
            round_bar(along(0.93), along(1.0), 0.030 * w, 8),
            swatch::BLACK,
        );
    }
    let hatch = [
        cut_ring([0.40, 0.31], [0.60, 0.45], 0.60, 0.3, [0.0, 0.0]),
        cut_ring([0.40, 0.31], [0.60, 0.45], 0.635, 0.3, [0.1, 0.1]),
    ];
    if let Some(hatch) = slab(b, &hatch) {
        add(m, budget, hatch, paint.darker(0.2));
    }
    tapered_box(
        m,
        budget,
        b,
        [[0.30, 0.35, 0.02], [0.70, 0.41, 0.09]],
        [0.1; 4],
        swatch::BLACK,
        true,
    );
    for x in [[0.22, 0.30], [0.70, 0.78]] {
        tapered_box(
            m,
            budget,
            b,
            [[x[0], 0.28, 0.94], [x[1], 0.34, 0.985]],
            [0.1; 4],
            swatch::YELLOW,
            true,
        );
    }
}

/// The radar carrier: two tracks, a low hull, a cab at the nose, two generator drums at the tail
/// and a three-facet reflector on two leaning legs.
pub(super) fn radar_truck(p: &Params, site: &Site, b: Box3, budget: &mut Budget, m: &mut Model) {
    let (paint, _) = colours(p);
    for (lo, hi, outer) in [
        ([0.0, 0.0, 0.0], [0.24, 0.32, 1.0], Side::W),
        ([0.76, 0.0, 0.0], [1.0, 0.32, 1.0], Side::E),
    ] {
        if let Some(track) = b.part(lo, hi) {
            m.try_add(
                budget,
                rounded_track(track, 5, outer, swatch::BLACK.lighter(0.08), paint),
            );
        }
    }
    let section = |at, y0, bottom, top| Section {
        at,
        y0,
        belt: 0.30,
        y1: 0.36,
        bottom,
        shoulder: 0.80,
        top,
    };
    if let Some(hull) = b.part([0.0, 0.0, 0.02], [1.0, 1.0, 0.98]) {
        let sections = [
            section(0.0, 0.24, 0.52, 0.66),
            section(0.08, 0.18, 0.56, 0.74),
            section(0.90, 0.18, 0.56, 0.74),
            section(1.0, 0.25, 0.52, 0.64),
        ];
        m.try_add(budget, body::body(hull, &sections, paint.darker(0.1)));
    }
    if let Some(cab) = b.part([0.04, 0.34, 0.68], [0.96, 0.64, 1.0]) {
        m.try_add(budget, body::cab(cab, 0.35, paint, swatch::GLASS));
    }
    // Two generator drums lying across the rear deck.
    for z in [0.10, 0.23] {
        add_round(
            m,
            budget,
            round_bar(
                b.point_at([0.10, 0.45, z]),
                b.point_at([0.90, 0.45, z]),
                0.09 * b.height(),
                12,
            ),
            paint.darker(0.2),
        );
    }

    // Two legs leaning forward to the back of the reflector, joined by a cross bar.
    let strut = |x0, x1, y, z0, z1| vec![[x0, y, z0], [x1, y, z0], [x1, y, z1], [x0, y, z1]];
    for (foot_x, head_x) in [(0.24, 0.36), (0.68, 0.56)] {
        if let Some(leg) = slab(
            b,
            &[
                strut(foot_x, foot_x + 0.08, 0.34, 0.30, 0.40),
                strut(head_x, head_x + 0.08, 0.78, 0.50, 0.53),
            ],
        ) {
            add(m, budget, leg, paint.darker(0.3));
        }
    }
    share_rod(
        m,
        budget,
        site,
        b,
        [[0.30, 0.55, 0.43], [0.70, 0.55, 0.43]],
        0.022 * b.width(),
        swatch::BLACK,
    );

    // The reflector: a middle facet leaning back and two wings angled toward the nose.
    let (foot, head) = ([0.58, 0.60], [1.0, 0.48]);
    let face_z = |y: f32| foot[1] + (y - foot[0]) * (head[1] - foot[1]) / (head[0] - foot[0]);
    // `[x, forward shift]` at each facet's two edges.
    let facets = [
        ([0.02, 0.07], [0.30, 0.0]),
        ([0.30, 0.0], [0.70, 0.0]),
        ([0.70, 0.0], [0.98, 0.07]),
    ];
    for (i, ([x0, s0], [x1, s1])) in facets.into_iter().enumerate() {
        let (low, high) = if i == 1 { (0.58, 1.0) } else { (0.64, 0.94) };
        let ring = |lift: f32| {
            vec![
                [x0, low, face_z(low) + s0 + lift],
                [x1, low, face_z(low) + s1 + lift],
                [x1, high, face_z(high) + s1 + lift],
                [x0, high, face_z(high) + s0 + lift],
            ]
        };
        if let Some(facet) = slab(b, &[ring(-0.02), ring(0.0)]) {
            let ink = if i == 1 { paint } else { paint.darker(0.18) };
            add(m, budget, facet, ink);
        }
    }
    // Three raised ribs on the middle facet.
    for k in 0..3 {
        let y = 0.66 + 0.11 * k as f32;
        let rib = |lift: f32| {
            vec![
                [0.33, y, face_z(y) + lift],
                [0.67, y, face_z(y) + lift],
                [0.67, y + 0.035, face_z(y + 0.035) + lift],
                [0.33, y + 0.035, face_z(y + 0.035) + lift],
            ]
        };
        if let Some(rib) = slab(b, &[rib(-0.002), rib(0.012)]) {
            add(m, budget, rib, paint.lighter(0.1));
        }
    }
    // The feed horn on its boom, out in front of the reflector.
    let horn = [0.5, 0.64, 0.66];
    share_rod(
        m,
        budget,
        site,
        b,
        [[0.5, 0.60, face_z(0.60)], horn],
        0.016 * b.width(),
        swatch::BLACK,
    );
    add_round(
        m,
        budget,
        round_bar(
            b.point_at(horn),
            b.point_at([0.5, 0.65, 0.625]),
            0.06 * b.width(),
            8,
        ),
        swatch::GREY.lighter(0.2),
    );
}

/// The vision slits painted on the sloped front of the casemate's upper house.
fn casemate_slits(b: Box3, house: &mut Model) {
    // The slits, painted on the house's sloped front.
    for [x0, x1] in [[0.22, 0.34], [0.66, 0.78]] {
        let origin = b.point_at([x0, 0.84, 0.61]);
        let across = b.point_at([x1, 0.84, 0.61]);
        let up = b.point_at([x0, 0.89, 0.582]);
        let slit = FaceFrame {
            o: origin,
            u: span(origin, across),
            v: span(origin, up),
        };
        house.try_decal(
            &mut Budget(u32::MAX),
            &slit,
            0.004 * b.length(),
            &WHOLE,
            swatch::GLASS,
        );
    }
}

/// The APC's raised casemate: a sloped superstructure toward the tail, a step down to the nose and
/// two thin raised guns.
fn casemate(p: &Params, site: &Site, b: Box3, budget: &mut Budget, m: &mut Model) {
    let (paint, _) = colours(p);
    let house = |y: f32, z0: f32, z1: f32, x: f32| {
        vec![[x, y, z0], [1.0 - x, y, z0], [1.0 - x, y, z1], [x, y, z1]]
    };
    for (level, (rings, ink)) in [
        (
            [house(0.52, 0.06, 0.80, 0.02), house(0.68, 0.06, 0.74, 0.04)],
            paint.darker(0.14),
        ),
        (
            [house(0.68, 0.06, 0.70, 0.04), house(1.0, 0.14, 0.52, 0.22)],
            paint.darker(0.06),
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let Some(part) = slab(b, &rings) else {
            continue;
        };
        let mut house = Model::new();
        house.add(part, ink, Look::Flat);
        if level == 1 {
            casemate_slits(b, &mut house);
        }
        m.try_add(budget, house);
    }
    for x in [0.34, 0.66] {
        share_bar(
            m,
            budget,
            site,
            b,
            [[x, 0.80, 0.62], [x, 0.99, 0.90]],
            0.022 * b.width(),
            swatch::BLACK,
        );
    }
}
