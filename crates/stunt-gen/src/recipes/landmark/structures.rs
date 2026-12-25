//! The models of the structure landmark kinds (#2804): arch, gate, pyramids and a donut shop.

use crate::parts::mark::{On, mark, rect};
use std::f32::consts::{PI, TAU};

use crate::prelude::*;
use crate::solid::{Ends, SideShading, circle};

use super::figures::{add_front, add_taper};
use super::monuments::add_square_tier;
use super::{add, add_box, part};

/// The Gateway Arch's stainless steel.
const STEEL: Colour = swatch::CHROME;

/// The cream limestone of the Arc de Triomphe.
const STONE: Colour = swatch::WALL;

/// The shaded stone of its cornices and frieze.
const STONE_DARK: Colour = Colour::hex(0xb0_a4_88);

/// The sand-coloured limestone of the Giza pyramids' steps.
const BLOCK: Colour = Colour::hex(0xc4_ac_78);

/// The dark red granite casing at the foot of Menkaure's pyramid.
const GRANITE: Colour = swatch::ROOF_BROWN;

/// The Gateway Arch in `b`, spanning its width in `x` with its legs along the river axis `z`:
/// the weighted catenary (`y = 693.86 - 68.77 cosh(0.01003 x)` feet) of an equilateral triangular
/// stainless-steel section that tapers from 54 feet a side at the foot to 17 at the top.
/// Faces up and down the arch are flat; a vertex points along `z`.
pub(super) fn gateway_arch(b: Box3, budget: &mut Budget, m: &mut Model) {
    const STEPS: usize = 32;
    // Half the centre-line span and the centre line's height, in metres.
    const HALF_SPAN: f32 = 88.0;
    const SCALE: f32 = 20.96;
    const FOOT: f32 = 9.5;
    const TOP: f32 = 3.0;
    let crown = SCALE * (3.0f32.cosh() - 1.0);
    let path: Vec<_> = (0..=STEPS)
        .map(|i| {
            let s = -1.0 + 2.0 * i as f32 / STEPS as f32;
            let y = SCALE * (3.0f32.cosh() - (3.0 * s).cosh());
            let radius = FOOT + (TOP - FOOT) * (y / crown).clamp(0.0, 1.0);
            ([HALF_SPAN * s, y, 0.0], radius)
        })
        .collect();
    let arch = Solid::sweep(
        &circle(1.0, 3, 0.75),
        &path,
        [0.0, 0.0, 1.0],
        Ends::Open,
        SideShading::Faceted,
    )
    .unwrap_or_default()
    .map(|[x, y, z]| [x, y.max(0.0), z]);
    add(m, budget, arch.fit_box(b), STEEL);
}

/// The Arc de Triomphe in `b`, its great arch open along `z` (the Champs-Élysées axis) and the
/// two lower arches through the piers along `x`: 50 m tall, 45 m wide and 22 m deep, the main arch
/// 29 m high and 15 m wide, the minor ones 19 m high and 8 m wide, under a sculpted frieze, a
/// cornice and an attic carrying 30 shields. Sculpture groups stand on the piers' broad faces.
/// Spends `budget` in the order below, so the last pieces drop first.
pub(super) fn arc_de_triomphe(b: Box3, budget: &mut Budget, m: &mut Model) {
    const PIER: f32 = 0.3375;
    let depth = 0.97 * b.length();
    let height = b.height();
    // Paving, then the piers with a lower arch through each.
    // The paving stops just inside the piers' outer walls, so no two share a plane.
    add_box(
        m,
        budget,
        b,
        [0.001, 0.0, 0.0],
        [0.999, 0.012, 1.0],
        swatch::GREY,
    );
    m.ground(GroundKind::Tarmac, |c| c == swatch::GREY.0);
    for centre in [PIER / 2.0, 1.0 - PIER / 2.0] {
        if let Ok(pier) = Solid::arch_opening(
            depth,
            0.62 * height,
            0.38 * depth,
            0.37 * height,
            0.27 * height,
            PIER * b.width(),
            8,
        ) {
            let at = b.point_at([centre, 0.0, 0.5]);
            add(m, budget, pier.yaw_deg(90.0).translate(at), STONE);
        }
    }
    // The lintel closing the great arch's round top between the piers.
    let (spring, crown) = (0.40, 0.58);
    let mut outline: Vec<[f32; 2]> = (0..=8)
        .map(|k| {
            let angle = PI * k as f32 / 8.0;
            [
                0.5 + (0.5 - PIER) * angle.cos(),
                spring + (crown - spring) * angle.sin(),
            ]
        })
        .collect();
    outline.extend([[PIER, 0.62], [1.0 - PIER, 0.62]]);
    add_front(m, budget, b, &outline, [0.015, 0.985], STONE);
    // The frieze, the cornice, the attic and its cap.
    add_box(
        m,
        budget,
        b,
        [0.005, 0.62, 0.01],
        [0.995, 0.72, 0.99],
        STONE_DARK,
    );
    add_box(m, budget, b, [0.0, 0.72, 0.0], [1.0, 0.76, 1.0], STONE_DARK);
    add_taper(
        m,
        budget,
        b,
        [0.015, 0.76, 0.03],
        [0.985, 0.96, 0.97],
        [0.004, 0.004, 0.01, 0.01],
        STONE,
    );
    add_box(
        m,
        budget,
        b,
        [0.01, 0.96, 0.03],
        [0.99, 1.0, 0.97],
        STONE_DARK,
    );
    // The sculpture groups on the broad faces of the piers.
    for (lo, hi) in [(0.0, 0.015), (0.985, 1.0)] {
        for (a, z) in [(0.035, 0.30), (0.70, 0.965)] {
            let group = [
                [a, 0.06],
                [z, 0.06],
                [z, 0.46],
                [f32::midpoint(a, z), 0.52],
                [a, 0.46],
            ];
            add_front(m, budget, b, &group, [lo, hi], STONE_DARK);
        }
    }
    // The shields along the attic.
    for (lo, hi) in [(0.0, 0.03), (0.97, 1.0)] {
        for k in 0..6 {
            let x = 0.12 + 0.152 * k as f32;
            add_taper(
                m,
                budget,
                b,
                [x, 0.82, lo],
                [x + 0.05, 0.90, hi],
                [0.2, 0.2, 0.0, 0.0],
                swatch::OCHRE,
            );
        }
    }
}

/// A Giza pyramid in `b`, its square base the box's footprint: stepped courses of rough limestone
/// blocks, the casing long stripped away. `cap` keeps the smooth casing at the top as Khafre's
/// pyramid does; `granite` casts the foot as the smooth dark granite casing at the foot of
/// Menkaure's. Neither is Khufu's, the Great Pyramid, stepped to its flat top.
pub(super) fn giza_pyramid(b: Box3, cap: bool, granite: bool, budget: &mut Budget, m: &mut Model) {
    const COURSES: usize = 15;
    const LEDGE: f32 = 0.010;
    // The half-width share of the slope at the course boundary `i`.
    let slope = |i: usize| 0.5 * (1.0 - 0.94 * i as f32 / COURSES as f32);
    let level = |i: usize| i as f32 / COURSES as f32;
    let first = if granite { 4 } else { 0 };
    let last = if cap { 11 } else { COURSES };
    if granite {
        add_square_tier(
            m,
            budget,
            b,
            [0.0, level(first)],
            (slope(0), slope(first)),
            GRANITE,
        );
    }
    for i in first..last {
        let top = (slope(i + 1) + LEDGE).min(slope(i));
        add_square_tier(
            m,
            budget,
            b,
            [level(i), level(i + 1)],
            (slope(i), top),
            BLOCK,
        );
    }
    if cap {
        add_square_tier(
            m,
            budget,
            b,
            [level(last), 1.0],
            (slope(last), slope(COURSES)),
            swatch::SAND,
        );
    }
}

/// Randy's Donuts in `b`, the 1952 drive-in in Inglewood, California: a low cream building with a
/// glazed front under a sloped awning and a brown roof edge, on an asphalt lot, carrying on its
/// roof the giant donut (32 ft, about 10 m, across) standing on edge, facing the road at `+z`.
/// Spends `budget` in the order below, so the last pieces drop first.
pub(super) fn randys_donuts(b: Box3, budget: &mut Budget, m: &mut Model) {
    add_box(m, budget, b, [0.0; 3], [1.0, 0.02, 1.0], swatch::ASPHALT);
    m.ground(GroundKind::Tarmac, |c| c == swatch::ASPHALT.0);
    let walls = add_box(
        m,
        budget,
        b,
        [0.06, 0.02, 0.14],
        [0.94, 0.408, 0.86],
        swatch::WALL,
    );
    add_box(
        m,
        budget,
        b,
        [0.05, 0.408, 0.13],
        [0.95, 0.439, 0.87],
        swatch::ROOF_WOOD,
    );
    // The donut, a torus in the x-y plane on a stub of a post.
    add_box(
        m,
        budget,
        b,
        [0.47, 0.439, 0.46],
        [0.53, 0.51, 0.54],
        swatch::ROOF_WOOD,
    );
    if let Some(piece) = part(b, [0.28, 0.469, 0.427], [0.72, 1.0, 0.573]) {
        let path: Vec<_> = (0..16u8)
            .map(|u| {
                let (s, c) = (TAU * f32::from(u) / 16.0).sin_cos();
                ([c, s, 0.0], 1.0)
            })
            .collect();
        let dough = circle(0.5, 6, 0.5);
        let donut = Solid::sweep(
            &dough,
            &path,
            [0.0, 0.0, 1.0],
            Ends::Closed,
            SideShading::Faceted,
        )
        .unwrap_or_default();
        add(m, budget, donut.fit_box(piece), swatch::WOOD);
    }
    if walls {
        // The glazed front under its awning, its mullions painted over the glass.
        let front = rect([0.10, 0.90], [0.061, 0.306]);
        mark(b, On::Front(0.86), 0.004, &front, swatch::GLASS).lay(m, budget);
        for k in 0..5u8 {
            let x = 0.10 + 0.2 * f32::from(k);
            let mullion = rect([x - 0.008, x + 0.008], [0.061, 0.306]);
            mark(b, On::Front(0.86), 0.004, &mullion, swatch::WALL).lay(m, budget);
        }
    }
    add_taper(
        m,
        budget,
        b,
        [0.04, 0.306, 0.86],
        [0.96, 0.378, 0.99],
        [0.0, 0.0, 0.0, 0.92],
        swatch::ROOF_WOOD,
    );
    if walls {
        // The takeaway window on the right side.
        let window = rect([0.38, 0.62], [0.122, 0.286]);
        mark(b, On::Right(0.94), 0.004, &window, swatch::GLASS).lay(m, budget);
    }
}
