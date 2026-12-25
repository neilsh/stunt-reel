//! A county-fair horse racetrack seen from the air: an oval dirt track round a grass infield
//! carrying a pond, hedges and a tote board, three roofed grandstand pavilions facing it, a
//! judges' tower, a round parade paddock with a striped tent beside it, and a row of stables.

use crate::parts::mark::{self, UP};
use crate::prelude::*;
use crate::solid::{BallTier, SideShading, ball};

/// A closed flat-shaded box from metre corners `lo` to `hi` when the budget can pay for it.
fn bx(m: &mut Model, budget: &mut Budget, lo: [f32; 3], hi: [f32; 3], colour: Colour) -> bool {
    m.try_add_box(budget, lo, hi, colour)
}

/// A thin triangular pennant: the vertical segment `base_lo`..`base_hi` at the pole, its tip at
/// `tip`, `half` thick either way along `thick`.
#[expect(
    clippy::too_many_arguments,
    reason = "the pole segment, tip, thickness direction and half-thickness are all caller-chosen"
)]
fn pennant(
    m: &mut Model,
    budget: &mut Budget,
    base_lo: [f32; 3],
    base_hi: [f32; 3],
    tip: [f32; 3],
    thick: [f32; 3],
    half: f32,
    colour: Colour,
) {
    let ring = |s: f32| {
        [base_lo, base_hi, tip]
            .map(|p| {
                [
                    p[0] + s * half * thick[0],
                    p[1] + s * half * thick[1],
                    p[2] + s * half * thick[2],
                ]
            })
            .to_vec()
    };
    if let Ok(flag) = Solid::loft(&[ring(-1.0), ring(1.0)], Caps::Both, SideShading::Faceted) {
        m.try_add_solid(budget, flag, colour, Look::Flat);
    }
}

/// A pointed gabled roof from `x0` to `x1`, its eaves at `eave` over `z_back`..`z_front` and its
/// ridge at `apex` over the middle of that span: one closed prism segment per colour in
/// `colours`, laid side by side along `x`, so the panels alternate as they are listed.
#[expect(
    clippy::too_many_arguments,
    reason = "the span, eave, ridge and panel colours are all caller-chosen"
)]
fn panel_roof(
    m: &mut Model,
    budget: &mut Budget,
    x0: f32,
    x1: f32,
    z_front: f32,
    z_back: f32,
    eave: f32,
    apex: f32,
    colours: &[Colour],
) {
    let z_mid = f32::midpoint(z_front, z_back);
    let ring = |xa: f32| vec![[xa, eave, z_back], [xa, eave, z_front], [xa, apex, z_mid]];
    let n = colours.len().max(1);
    for k in 0..n {
        let xa = x0 + (x1 - x0) * k as f32 / n as f32;
        let xb = x0 + (x1 - x0) * (k as f32 + 1.0) / n as f32;
        if let Ok(roof) = Solid::loft(&[ring(xa), ring(xb)], Caps::Both, SideShading::Faceted) {
            let colour = colours
                .get(k)
                .copied()
                .unwrap_or_else(|| colours.first().copied().unwrap_or(swatch::WHITE));
            m.try_add_solid(budget, roof, colour, Look::Flat);
        }
    }
}

/// Builds the racetrack into `m`, spending from `budget` in piece order, so the two ground slabs
/// and the judges' tower alone already reach every face of the box at the floor budget.
pub(super) fn build(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let [width, _, depth] = bounds.size();
    let min = bounds.min();
    let x = |f: f32| f.mul_add(width, min[0]);
    let z = |f: f32| f.mul_add(depth, min[2]);
    let ym = |metres: f32| min[1] + metres;
    let p = |fx: f32, my: f32, fz: f32| [x(fx), ym(my), z(fz)];

    // The ground first: the two slabs meet at `z` 0.46 with no overlap, each about 0.1 m high.
    let grassed = bx(
        m,
        budget,
        p(0.0, 0.0, 0.46),
        p(1.0, 0.1, 1.0),
        swatch::GRASS,
    );
    bx(
        m,
        budget,
        p(0.0, 0.0, 0.0),
        p(1.0, 0.1, 0.46),
        swatch::ASPHALT,
    );

    // The judges' tower in the infield by the finish, its flagpole and pennant reaching the very
    // top of the box: with the slabs, every face of the box is reached within the floor budget.
    bx(
        m,
        budget,
        p(0.51, 0.04, 0.70),
        p(0.53, 4.6, 0.72),
        swatch::WHITE,
    );
    bx(
        m,
        budget,
        p(0.505, 3.6, 0.695),
        p(0.535, 5.2, 0.725),
        swatch::WALL,
    );
    bx(
        m,
        budget,
        p(0.502, 4.15, 0.692),
        p(0.538, 4.85, 0.728),
        swatch::GLASS,
    );
    bx(
        m,
        budget,
        p(0.50, 5.2, 0.69),
        p(0.54, 5.45, 0.73),
        swatch::DARK_RED,
    );
    let pole_x = x(0.52);
    let pole_z = z(0.71);
    let top = bounds.max()[1];
    m.try_add_solid(
        budget,
        Solid::beam(
            [pole_x, ym(5.0), pole_z],
            [pole_x, top, pole_z],
            [1.0, 0.0, 0.0],
            0.07,
        ),
        swatch::CHROME,
        Look::Flat,
    );
    pennant(
        m,
        budget,
        [pole_x, top - 1.0, pole_z],
        [pole_x, top, pole_z],
        [pole_x + 2.2, top - 0.45, pole_z],
        [0.0, 0.0, 1.0],
        0.05,
        swatch::RED,
    );

    // The oval dirt track as one closed sweep: a flat 9 m wide section carried round a centreline
    // of two straights joined by semicircular ends. Its foot is buried in the grass, its top
    // stands about 0.05 m proud of the slab.
    let track_half = 4.5;
    let centre_r = (z(0.94) - z(0.55)) / 2.0 - track_half;
    let centre_z = f32::midpoint(z(0.55), z(0.94));
    let centre_l = x(0.08) + centre_r + track_half;
    let centre_rgt = x(0.92) - centre_r - track_half;
    let oval = |radius: f32| -> Vec<[f32; 3]> {
        let arc = |cx: f32, start: f32| -> Vec<[f32; 3]> {
            (1..=8u32)
                .map(|k| {
                    let a = start + std::f32::consts::PI * k as f32 / 8.0;
                    let (sin, cos) = a.sin_cos();
                    [cx + radius * cos, 0.0, centre_z + radius * sin]
                })
                .collect()
        };
        let mut pts = vec![
            [centre_l, 0.0, centre_z - radius],
            [centre_rgt, 0.0, centre_z - radius],
        ];
        pts.extend(arc(centre_rgt, -std::f32::consts::FRAC_PI_2));
        pts.push([centre_l, 0.0, centre_z + radius]);
        pts.extend(arc(centre_l, std::f32::consts::FRAC_PI_2));
        pts.truncate(pts.len().saturating_sub(1));
        pts
    };
    // The track is painted on the grass, one quad to each step round the oval.
    let (outer, inner) = (oval(centre_r + track_half), oval(centre_r - track_half));
    mark::together(m, budget, |m, budget| {
        let next = |pts: &[[f32; 3]], k: usize| pts.get((k + 1) % pts.len()).copied();
        for (k, (&a, &b)) in outer.iter().zip(&inner).enumerate().filter(|_| grassed) {
            if let (Some(c), Some(d)) = (next(&outer, k), next(&inner, k)) {
                mark::quad(
                    [a, c, d, b].map(|[px, _, pz]| [px, ym(0.1), pz]),
                    UP,
                    0.01,
                    swatch::DIRT,
                    budget,
                    m,
                );
            }
        }
    });

    // The low white inner rail: a square tube swept round the oval just inside the track's inner
    // edge, on a row of short posts that stand on the track and end inside the tube.
    let rail_base = oval(centre_r - track_half + 0.35);
    let mut rail_pts: Vec<[f32; 3]> = Vec::new();
    for (k, &a) in rail_base.iter().enumerate() {
        let Some(&b) = rail_base.get((k + 1) % rail_base.len()) else {
            continue;
        };
        let len = (b[0] - a[0]).hypot(b[2] - a[2]);
        let steps = (1..=128u32).find(|&s| s as f32 * 24.0 >= len).unwrap_or(1);
        for s in 0..steps {
            let t = s as f32 / steps as f32;
            rail_pts.push([a[0] + (b[0] - a[0]) * t, 0.0, a[2] + (b[2] - a[2]) * t]);
        }
    }
    let rail_path: Vec<([f32; 3], f32)> = rail_pts
        .iter()
        .map(|q| ([q[0], ym(0.85), q[2]], 1.0))
        .collect();
    let rail_section = [[-0.07, -0.07], [0.07, -0.07], [0.07, 0.07], [-0.07, 0.07]];
    if let Ok(rail) = Solid::sweep(
        &rail_section,
        &rail_path,
        [0.0, 1.0, 0.0],
        Ends::Closed,
        SideShading::Smooth,
    ) {
        m.try_add_solid(budget, rail, swatch::WHITE, Look::Smooth);
    }
    for q in &rail_pts {
        bx(
            m,
            budget,
            [q[0] - 0.09, ym(0.02), q[2] - 0.09],
            [q[0] + 0.09, ym(0.9), q[2] + 0.09],
            swatch::WHITE,
        );
    }

    // The finish post on the infield edge of the south straight, in front of the stand, and the
    // start gate across the track further west along the same straight.
    let finish = [x(0.64), z(0.68)];
    bx(
        m,
        budget,
        [finish[0] - 0.14, ym(0.04), finish[1] - 0.14],
        [finish[0] + 0.14, ym(3.0), finish[1] + 0.14],
        swatch::WHITE,
    );
    m.try_add_solid(
        budget,
        ball(BallTier::Ring).fit(
            [finish[0] - 0.3, ym(2.85), finish[1] - 0.3],
            [finish[0] + 0.3, ym(3.45), finish[1] + 0.3],
        ),
        swatch::RED,
        Look::Smooth,
    );
    let gate_x = x(0.30);
    for gz in [z(0.535), z(0.685)] {
        bx(
            m,
            budget,
            [gate_x - 0.16, ym(0.04), gz - 0.16],
            [gate_x + 0.16, ym(2.6), gz + 0.16],
            swatch::DARK_WOOD,
        );
    }
    m.try_add_solid(
        budget,
        Solid::beam(
            [gate_x, ym(2.45), z(0.53)],
            [gate_x, ym(2.45), z(0.69)],
            [1.0, 0.0, 0.0],
            0.14,
        ),
        swatch::DARK_WOOD,
        Look::Flat,
    );
    // The infield pond: an elliptical disc sunk into the grass with a grassy island on it, a
    // stone plinth and a fountain jet rising from the island. The pond and jet are marked plain
    // ground, so their blue stays blue rather than drawing as the water ramp's pattern.
    let pond_cx = x(0.36);
    let pond_cz = z(0.745);
    m.try_add_solid(
        budget,
        Solid::cone(1.0, 1.0, 0.18, 10).fit(
            [pond_cx - 6.5, ym(0.02), pond_cz - 3.0],
            [pond_cx + 6.5, ym(0.20), pond_cz + 3.0],
        ),
        swatch::WATER,
        Look::Flat,
    );
    m.try_add_solid(
        budget,
        Solid::cone(1.0, 1.0, 0.20, 8).fit(
            [pond_cx - 1.6, ym(0.18), pond_cz - 1.1],
            [pond_cx + 1.6, ym(0.38), pond_cz + 1.1],
        ),
        swatch::GRASS,
        Look::Flat,
    );
    m.try_add_solid(
        budget,
        Solid::cone(0.5, 0.5, 0.35, 6).fit(
            [pond_cx - 0.5, ym(0.36), pond_cz - 0.5],
            [pond_cx + 0.5, ym(0.55), pond_cz + 0.5],
        ),
        swatch::WALL,
        Look::Flat,
    );
    m.try_add_solid(
        budget,
        Solid::cone(0.35, 0.03, 1.1, 6).fit(
            [pond_cx - 0.35, ym(0.5), pond_cz - 0.35],
            [pond_cx + 0.35, ym(1.7), pond_cz + 0.35],
        ),
        swatch::WATER,
        Look::Flat,
    );
    m.ground(GroundKind::Plain, |c| c == swatch::WATER.0);

    // Steeplechase obstacles across the far straight: two green hedges with a white-railed brush
    // fence between them, each spanning the track from just inside its inner edge to its outer.
    for fx in [0.34f32, 0.70] {
        bx(
            m,
            budget,
            [x(fx) - 0.55, ym(0.02), z(0.845)],
            [x(fx) + 0.55, ym(0.95), z(0.925)],
            swatch::GREEN,
        );
    }
    let rail_x = x(0.52);
    for fz in [0.85f32, 0.92] {
        bx(
            m,
            budget,
            [rail_x - 0.14, ym(0.02), z(fz) - 0.14],
            [rail_x + 0.14, ym(1.5), z(fz) + 0.14],
            swatch::WHITE,
        );
    }
    for ry in [0.8f32, 1.35] {
        m.try_add_solid(
            budget,
            Solid::beam(
                [rail_x, ym(ry), z(0.85)],
                [rail_x, ym(ry), z(0.92)],
                [1.0, 0.0, 0.0],
                0.07,
            ),
            swatch::WHITE,
            Look::Flat,
        );
    }
    bx(
        m,
        budget,
        [rail_x - 0.4, ym(1.42), z(0.855)],
        [rail_x + 0.4, ym(1.75), z(0.915)],
        swatch::GREEN,
    );

    // The tote board in the eastern infield: two legs, a blank dark panel with a pale blank face
    // toward the stand and a gold bar along its top.
    let tote_x = x(0.72);
    let tote_z = z(0.715);
    for lx in [tote_x - 1.7, tote_x + 1.7] {
        bx(
            m,
            budget,
            [lx - 0.12, ym(0.04), tote_z - 0.12],
            [lx + 0.12, ym(1.8), tote_z + 0.12],
            swatch::DARK_WOOD,
        );
    }
    let boarded = bx(
        m,
        budget,
        [tote_x - 2.2, ym(1.6), tote_z - 0.12],
        [tote_x + 2.2, ym(4.4), tote_z + 0.12],
        swatch::DARK_WOOD,
    );
    let face = tote_z - 0.12;
    if boarded {
        mark::quad(
            [
                [tote_x - 1.9, ym(1.9), face],
                [tote_x + 1.9, ym(1.9), face],
                [tote_x + 1.9, ym(4.1), face],
                [tote_x - 1.9, ym(4.1), face],
            ],
            [0.0, 0.0, -1.0],
            0.01,
            swatch::WALL,
            budget,
            m,
        );
    }
    bx(
        m,
        budget,
        [tote_x - 2.4, ym(4.4), tote_z - 0.2],
        [tote_x + 2.4, ym(4.65), tote_z + 0.2],
        swatch::GOLD,
    );

    // A paved walkway in front of the stand, then three separate seating pavilions along `x`
    // with stair gaps between them: the middle pavilion is wider, its tiers climb higher and
    // its roof stands taller than its neighbours'.
    bx(
        m,
        budget,
        p(0.20, 0.10, 0.522),
        p(0.82, 0.24, 0.548),
        swatch::GREY,
    );
    for gap_fx in [0.38f32, 0.65] {
        let gx = x(gap_fx);
        for i in 0..3u32 {
            let fz_front = 0.52 - 0.19 * i as f32 / 3.0;
            let fz_back = 0.52 - 0.19 * (i as f32 + 1.0) / 3.0;
            bx(
                m,
                budget,
                [gx - 1.3, ym(0.04), z(fz_back)],
                [gx + 1.3, ym(1.4 + 1.4 * i as f32), z(fz_front)],
                swatch::GREY,
            );
        }
    }
    // Each pavilion: (x span, tier base and step, eave and ridge heights, roof panel count,
    // pennant colour).
    let pavilions = [
        (
            0.205f32,
            0.365f32,
            1.2f32,
            1.5f32,
            7.4f32,
            9.3f32,
            4usize,
            swatch::SIGNAL_ORANGE,
        ),
        (0.395, 0.635, 1.5, 1.7, 8.8, 11.4, 4, swatch::RED),
        (0.665, 0.815, 1.2, 1.5, 7.4, 9.3, 4, swatch::SIGNAL_ORANGE),
    ];
    for (index, &(fx0, fx1, tier_base, tier_step, eave, apex, panels, pennant_colour)) in
        pavilions.iter().enumerate()
    {
        for i in 0..3u32 {
            let fz_front = 0.52 - 0.19 * i as f32 / 3.0;
            let fz_back = 0.52 - 0.19 * (i as f32 + 1.0) / 3.0;
            let top_m = tier_base + tier_step * i as f32;
            // The top tier takes the seat colour, so each pavilion ends in a dark-red row.
            let tier_colour = if i == 2 {
                swatch::DARK_RED
            } else {
                swatch::WOOD
            };
            bx(
                m,
                budget,
                p(fx0, 0.04, fz_back),
                p(fx1, top_m, fz_front),
                tier_colour,
            );
        }
        bx(
            m,
            budget,
            p(fx0 + 0.003, 0.02, 0.335),
            p(fx1 - 0.003, eave + 0.3, 0.35),
            swatch::WALL,
        );
        // The tent-like pointed roof: alternating white and gold panels along `x`, dark-red
        // trim along the ridge and the front eave.
        let panel_colours: Vec<Colour> = (0..panels)
            .map(|k| {
                if (k + index) % 2 == 0 {
                    swatch::WHITE
                } else {
                    swatch::GOLD
                }
            })
            .collect();
        let roof_x0 = x(fx0) - 0.6;
        let roof_x1 = x(fx1) + 0.6;
        panel_roof(
            m,
            budget,
            roof_x0,
            roof_x1,
            z(0.55),
            z(0.285),
            ym(eave),
            ym(apex),
            &panel_colours,
        );
        let roof_z_mid = f32::midpoint(z(0.55), z(0.285));
        m.try_add_solid(
            budget,
            Solid::beam(
                [roof_x0 - 0.25, ym(apex), roof_z_mid],
                [roof_x1 + 0.25, ym(apex), roof_z_mid],
                [0.0, 0.0, 1.0],
                0.14,
            ),
            swatch::DARK_RED,
            Look::Flat,
        );
        bx(
            m,
            budget,
            [roof_x0 - 0.25, ym(eave - 0.22), z(0.55) - 0.12],
            [roof_x1 + 0.25, ym(eave + 0.04), z(0.55) + 0.18],
            swatch::DARK_RED,
        );
        // A centre post on the walkway carrying the front eave, its top buried in the roof slope.
        let post_roof_y = eave + (0.55 - 0.533) / (0.55 - 0.4175) * (apex - eave);
        let px = x(f32::midpoint(fx0, fx1));
        let pz = z(0.533);
        bx(
            m,
            budget,
            [px - 0.16, ym(0.2), pz - 0.16],
            [px + 0.16, ym(post_roof_y - 0.05), pz + 0.16],
            swatch::DARK_WOOD,
        );
        // A pennant on a pole at the ridge midpoint.
        let pole_x = x(f32::midpoint(fx0, fx1));
        m.try_add_solid(
            budget,
            Solid::beam(
                [pole_x, ym(apex - 0.3), roof_z_mid],
                [pole_x, ym(apex + 1.4), roof_z_mid],
                [1.0, 0.0, 0.0],
                0.05,
            ),
            swatch::CHROME,
            Look::Flat,
        );
        pennant(
            m,
            budget,
            [pole_x, ym(apex + 0.45), roof_z_mid],
            [pole_x, ym(apex + 1.35), roof_z_mid],
            [pole_x + 1.8, ym(apex + 0.9), roof_z_mid],
            [0.0, 0.0, 1.0],
            0.04,
            pennant_colour,
        );
    }

    // The paved half: a round parade paddock with a sand floor inside a white rail on posts.
    let pad_x = x(0.28);
    let pad_z = z(0.20);
    m.try_add_solid(
        budget,
        Solid::cone(1.0, 1.0, 0.22, 12).fit(
            [pad_x - 7.7, ym(0.02), pad_z - 7.7],
            [pad_x + 7.7, ym(0.24), pad_z + 7.7],
        ),
        swatch::SAND,
        Look::Flat,
    );
    let pad_pts: Vec<[f32; 3]> = (0..16u32)
        .map(|k| {
            let a = std::f32::consts::TAU * k as f32 / 16.0;
            let (sin, cos) = a.sin_cos();
            [pad_x + 8.0 * cos, ym(0.95), pad_z + 8.0 * sin]
        })
        .collect();
    let pad_path: Vec<([f32; 3], f32)> = pad_pts.iter().map(|&q| (q, 1.0)).collect();
    let pad_section = [[-0.07, -0.07], [0.07, -0.07], [0.07, 0.07], [-0.07, 0.07]];
    if let Ok(rail) = Solid::sweep(
        &pad_section,
        &pad_path,
        [0.0, 1.0, 0.0],
        Ends::Closed,
        SideShading::Faceted,
    ) {
        m.try_add_solid(budget, rail, swatch::WHITE, Look::Flat);
    }
    for q in pad_pts.iter().step_by(2) {
        bx(
            m,
            budget,
            [q[0] - 0.09, ym(0.02), q[2] - 0.09],
            [q[0] + 0.09, ym(0.98), q[2] + 0.09],
            swatch::WHITE,
        );
    }

    // A striped round tent beside the paddock: eight wedge sectors alternating down the wall
    // and over the conical roof, with a finial pole and pennant at its apex.
    let tent_x = x(0.47);
    let tent_z = z(0.20);
    let tent_r = 4.2f32;
    for k in 0..8u32 {
        let a0 = std::f32::consts::TAU * k as f32 / 8.0;
        let a1 = std::f32::consts::TAU * (k as f32 + 1.0) / 8.0;
        let edge = |a: f32, y: f32| {
            let (sin, cos) = a.sin_cos();
            [tent_x + tent_r * cos, y, tent_z + tent_r * sin]
        };
        let wall_lo = [tent_x, ym(0.04), tent_z];
        let wall_hi = [tent_x, ym(2.3), tent_z];
        if let Ok(wall) = Solid::loft(
            &[
                vec![wall_lo, edge(a0, ym(0.04)), edge(a1, ym(0.04))],
                vec![wall_hi, edge(a0, ym(2.3)), edge(a1, ym(2.3))],
            ],
            Caps::Both,
            SideShading::Faceted,
        ) {
            let colour = if k % 2 == 0 {
                swatch::WHITE
            } else {
                swatch::DARK_RED
            };
            m.try_add_solid(budget, wall, colour, Look::Flat);
        }
        let apex_pt = [tent_x, ym(4.25), tent_z];
        if let Ok(roof) = Solid::loft(
            &[
                vec![wall_hi, edge(a0, ym(2.3)), edge(a1, ym(2.3))],
                vec![apex_pt, apex_pt, apex_pt],
            ],
            Caps::Both,
            SideShading::Faceted,
        ) {
            let colour = if k % 2 == 0 {
                swatch::GOLD
            } else {
                swatch::WHITE
            };
            m.try_add_solid(budget, roof, colour, Look::Flat);
        }
    }
    m.try_add_solid(
        budget,
        Solid::beam(
            [tent_x, ym(3.9), tent_z],
            [tent_x, ym(5.1), tent_z],
            [1.0, 0.0, 0.0],
            0.06,
        ),
        swatch::CHROME,
        Look::Flat,
    );
    pennant(
        m,
        budget,
        [tent_x, ym(4.35), tent_z],
        [tent_x, ym(5.05), tent_z],
        [tent_x + 1.4, ym(4.7), tent_z],
        [0.0, 0.0, 1.0],
        0.04,
        swatch::SIGNAL_ORANGE,
    );

    // A row of three small stables along the southern edge of the paved half, each with its own
    // wall and gabled roof colour and a dark door painted on its front face.
    for (fx0, fx1, wall, roof_colour) in [
        (0.62f32, 0.695f32, swatch::WHITE, swatch::DARK_RED),
        (0.71, 0.785, swatch::WOOD, swatch::GREEN),
        (0.80, 0.875, swatch::BRICK, swatch::GOLD),
    ] {
        let stable = bx(m, budget, p(fx0, 0.04, 0.045), p(fx1, 2.6, 0.115), wall);
        panel_roof(
            m,
            budget,
            x(fx0) - 0.5,
            x(fx1) + 0.5,
            z(0.125),
            z(0.035),
            ym(2.5),
            ym(4.0),
            &[roof_colour],
        );
        let cx = x(f32::midpoint(fx0, fx1));
        let front = z(0.115);
        if !stable {
            continue;
        }
        mark::quad(
            [
                [cx - 1.1, ym(0.04), front],
                [cx + 1.1, ym(0.04), front],
                [cx + 1.1, ym(1.9), front],
                [cx - 1.1, ym(1.9), front],
            ],
            [0.0, 0.0, 1.0],
            0.01,
            swatch::DARK_WOOD,
            budget,
            m,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_overlap::coplanar_colour_overlaps;
    use crate::testing::{corners_in, toml_row};

    const ROW: &str = r#"{ kind = "racetrack" }"#;

    fn mesh_at(budget: u32) -> stunt_core::world::OpenModelMesh {
        let site = Site {
            size: [109.4, 13.7, 80.1],
            seed: 0,
            budget,
        };
        build_row("stadium", toml_row(ROW), &site).expect("racetrack builds")
    }

    #[test]
    fn racetrack_has_no_flickering_faces() {
        let mesh = mesh_at(2000);
        assert_eq!(coplanar_colour_overlaps(&mesh, 1e-4), Vec::<String>::new());
    }

    #[test]
    fn racetrack_draws_every_piece_at_budget_2000() {
        let at_2000 = mesh_at(2000);
        let at_10000 = mesh_at(10000);
        assert_eq!(
            at_2000.triangles.len(),
            at_10000.triangles.len(),
            "every piece is drawn at budget 2000"
        );
    }

    /// Box shares `(fx, y, fz)` of a mesh corner in the test box.
    fn shares(q: &[f32; 3]) -> (f32, f32, f32) {
        (q[0] / 109.4 + 0.5, q[1], q[2] / 80.1 + 0.5)
    }

    #[test]
    fn racetrack_reaches_the_box_top_only_at_the_judges_pennant() {
        let mesh = mesh_at(2000);
        let red = corners_in(&mesh, swatch::RED);
        assert!(!red.is_empty(), "a red pennant flies");
        assert!(
            red.iter().any(|q| (q[1] - 13.7).abs() < 1e-3),
            "a red corner touches the box top"
        );
        let dirt = corners_in(&mesh, swatch::DIRT);
        assert!(!dirt.is_empty(), "the dirt track");
        for q in &dirt {
            let (fx, _, fz) = shares(q);
            assert!(
                (0.07..=0.93).contains(&fx) && (0.54..=0.95).contains(&fz),
                "dirt corner outside the track's oval band: {q:?}"
            );
        }
    }

    #[test]
    fn the_judges_tower_stands_in_the_infield() {
        let mesh = mesh_at(2000);
        let glass = corners_in(&mesh, swatch::GLASS);
        assert!(!glass.is_empty(), "the tower's glazed cab");
        for q in &glass {
            let (_, _, fz) = shares(q);
            assert!(
                (0.67..=0.82).contains(&fz),
                "tower corner outside the infield: {q:?}"
            );
        }
    }

    #[test]
    fn the_pond_is_plain_ground_in_the_infield() {
        let mesh = mesh_at(2000);
        let water = corners_in(&mesh, swatch::WATER);
        assert!(!water.is_empty(), "the pond");
        for q in &water {
            let (fx, _, fz) = shares(q);
            assert!(
                (0.29..=0.43).contains(&fx) && (0.70..=0.79).contains(&fz),
                "water corner outside the infield pond: {q:?}"
            );
        }
        for (index, colours) in mesh.corner_colours.iter().enumerate() {
            let level = mesh.triangles[index]
                .0
                .iter()
                .all(|c| (c[1] - mesh.triangles[index].0[0][1]).abs() < 1e-4);
            if level && colours.first().copied() == Some(swatch::WATER.0) {
                let ground = mesh
                    .materials
                    .slots()
                    .nth(usize::from(mesh.material_slot(index)))
                    .map_or(GroundKind::ByColour, |material| material.ground);
                assert_eq!(ground, GroundKind::Plain, "pond triangle {index}");
            }
        }
    }

    #[test]
    fn three_pavilions_hedges_and_a_tote_board_fill_the_infield_side() {
        let mesh = mesh_at(2000);
        // Gold roof panels stand high over each of the three pavilion spans, the middle
        // span's ridge highest of all.
        let gold = corners_in(&mesh, swatch::GOLD);
        let ridge = |lo: f32, hi: f32| {
            gold.iter()
                .map(shares)
                .filter(|(fx, y, fz)| {
                    (lo..=hi).contains(fx) && *y > 6.0 && (0.27..=0.56).contains(fz)
                })
                .map(|(_, y, _)| y)
                .fold(f32::NEG_INFINITY, f32::max)
        };
        let (left, middle, right) = (ridge(0.19, 0.37), ridge(0.39, 0.64), ridge(0.66, 0.83));
        assert!(
            left > 9.0 && right > 9.0,
            "side pavilion roofs: {left}, {right}"
        );
        assert!(
            middle > left && middle > right,
            "middle ridge tallest: {middle}"
        );
        // Green hedges cross the far straight, and the tote board's gold bar stands in the
        // eastern infield below the roofs.
        let green = corners_in(&mesh, swatch::GREEN);
        assert!(
            green.iter().any(|q| {
                let (fx, y, fz) = shares(q);
                (0.83..=0.94).contains(&fz) && y > 0.9 && (0.32..=0.72).contains(&fx)
            }),
            "a hedge on the far straight"
        );
        assert!(
            gold.iter().any(|q| {
                let (fx, y, fz) = shares(q);
                (0.69..=0.75).contains(&fx)
                    && (4.3..=4.8).contains(&y)
                    && (0.70..=0.73).contains(&fz)
            }),
            "the tote board's top bar"
        );
    }

    #[test]
    fn the_paved_half_has_a_paddock_a_tent_and_three_stables() {
        let mesh = mesh_at(2000);
        // The sand parade ring in the western paved half.
        let sand = corners_in(&mesh, swatch::SAND);
        assert!(
            sand.iter().any(|q| {
                let (fx, y, fz) = shares(q);
                (0.20..=0.36).contains(&fx) && (0.09..=0.31).contains(&fz) && y > 0.2
            }),
            "the paddock's sand floor"
        );
        // Dark-red stripes on the round tent beside it, south of the stand.
        let dark_red = corners_in(&mesh, swatch::DARK_RED);
        assert!(
            dark_red.iter().any(|q| {
                let (fx, y, fz) = shares(q);
                (0.42..=0.52).contains(&fx) && fz < 0.28 && (0.1..=2.4).contains(&y)
            }),
            "a striped tent wall"
        );
        // Three stables along the southern edge, one roof colour apiece.
        for (colour, name) in [
            (swatch::DARK_RED, "dark red"),
            (swatch::GREEN, "green"),
            (swatch::GOLD, "gold"),
        ] {
            let corners = corners_in(&mesh, colour);
            assert!(
                corners.iter().any(|q| {
                    let (fx, y, fz) = shares(q);
                    fx > 0.6 && fz < 0.16 && (2.4..=4.1).contains(&y)
                }),
                "a {name} stable roof"
            );
        }
    }
}
