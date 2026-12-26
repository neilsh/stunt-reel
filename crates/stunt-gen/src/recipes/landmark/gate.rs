//! The pagoda gate landmark.

use crate::parts::mark::{On, mark, rect};
use stunt_core::contracts::EmissiveMaterial;

use crate::prelude::*;
use crate::solid::{BallTier, SideShading, ball, taper_box};

use super::{add, add_box, part, upright};

/// The lanterns' night glow.
const LANTERN_GLOW: [u8; 3] = [220, 70, 40];

/// Jade roof tiles, this gate's own likeness colour: no swatch role names it.
const TILE: Colour = Colour::rgb(52, 108, 84);

/// A hipped roof loft: a fascia ring under an upturned eave joined to a smaller top rectangle.
fn hipped_roof(
    b: Box3,
    eave: [[f32; 2]; 2],
    eave_y: [f32; 2],
    top: [[f32; 2]; 2],
    y_top: f32,
) -> Option<Solid> {
    let [x0, x1] = eave[0];
    let [z0, z1] = eave[1];
    let [tx0, tx1] = top[0];
    let [tz0, tz1] = top[1];
    let outline = |a0: f32, a1: f32, c0: f32, c1: f32| {
        [
            [a0, c0],
            [f32::midpoint(a0, a1), c0],
            [a1, c0],
            [a1, f32::midpoint(c0, c1)],
            [a1, c1],
            [f32::midpoint(a0, a1), c1],
            [a0, c1],
            [a0, f32::midpoint(c0, c1)],
        ]
    };
    let eave_xz = outline(x0, x1, z0, z1);
    let top_xz = outline(tx0, tx1, tz0, tz1);
    let [y_mid, y_corner] = eave_y;
    // Both edges of the fascia rise at the corners (the even points), so the eave curls.
    let edge = |drop: f32| -> Vec<[f32; 3]> {
        eave_xz
            .iter()
            .enumerate()
            .map(|(k, &[x, z])| {
                let y = if k % 2 == 0 { y_corner } else { y_mid };
                b.point_at([x, y - drop, z])
            })
            .collect()
    };
    let rings = [
        edge(0.015),
        edge(0.0),
        top_xz.map(|[x, z]| b.point_at([x, y_top, z])).to_vec(),
    ];
    Solid::loft(&rings, Caps::Both, SideShading::Faceted).ok()
}

/// A ridge-end ornament lofted up and outward from the ridge, its tip at the top of the box.
fn ridge_tip(b: Box3, right: bool) -> Option<Solid> {
    let station = |x: f32, y_lo: f32, y_hi: f32, half_z: f32| {
        let x = if right { 1.0 - x } else { x };
        [
            b.point_at([x, y_lo, 0.5 - half_z]),
            b.point_at([x, y_lo, 0.5 + half_z]),
            b.point_at([x, y_hi, 0.5 + half_z]),
            b.point_at([x, y_hi, 0.5 - half_z]),
        ]
        .to_vec()
    };
    let rings = [
        station(0.285, 0.905, 0.95, 0.03),
        station(0.255, 0.935, 0.98, 0.025),
        station(0.228, 0.97, 1.0, 0.012),
    ];
    Solid::loft(&rings, Caps::Both, SideShading::Faceted).ok()
}

/// The pagoda gate landmark in `b`, spending `budget` piece by piece so the last drop first.
pub(super) fn pagoda_gate(b: Box3, budget: &mut Budget, m: &mut Model) {
    // 1. Stone step.
    add_box(
        m,
        budget,
        b,
        [0.03, 0.0, 0.05],
        [0.97, 0.07, 0.95],
        swatch::GREY,
    );
    // 2. Lower roof.
    if let Some(roof) = hipped_roof(
        b,
        [[0.0, 1.0], [0.0, 1.0]],
        [0.52, 0.57],
        [[0.18, 0.82], [0.38, 0.62]],
        0.69,
    ) {
        add(m, budget, roof, TILE);
    }
    // 3. Upper roof.
    if let Some(roof) = hipped_roof(
        b,
        [[0.1, 0.9], [0.08, 0.92]],
        [0.76, 0.81],
        [[0.26, 0.74], [0.48, 0.52]],
        0.93,
    ) {
        add(m, budget, roof, TILE);
    }
    // 4. Upper storey between the roofs.
    let storey = add_box(
        m,
        budget,
        b,
        [0.22, 0.66, 0.3],
        [0.78, 0.78, 0.7],
        swatch::RED,
    );
    // 5. Two end piers.
    add_box(
        m,
        budget,
        b,
        [0.06, 0.07, 0.25],
        [0.19, 0.50, 0.75],
        swatch::BRICK,
    );
    add_box(
        m,
        budget,
        b,
        [0.81, 0.07, 0.25],
        [0.94, 0.50, 0.75],
        swatch::BRICK,
    );
    // 6. Lintel beam over the open passage.
    add_box(
        m,
        budget,
        b,
        [0.05, 0.45, 0.2],
        [0.95, 0.52, 0.8],
        swatch::DARK_RED,
    );
    // 7. Four round red columns flanking the passage.
    for x in [0.34, 0.66] {
        for z in [0.22, 0.78] {
            add(
                m,
                budget,
                upright(b, [x, z], [0.07, 0.45], 0.022 * b.width(), 1.0, 8),
                swatch::RED,
            );
        }
    }
    // 8. Ridge beam.
    add_box(
        m,
        budget,
        b,
        [0.25, 0.92, 0.47],
        [0.75, 0.945, 0.53],
        swatch::GOLD,
    );
    // 9. Two upturned ridge-end ornaments reaching the top of the box.
    for right in [false, true] {
        if let Some(tip) = ridge_tip(b, right) {
            add(m, budget, tip, swatch::RED);
        }
    }
    // 10. A blank name board under the lintel: two pale bars on red, no words.
    let board = add_box(
        m,
        budget,
        b,
        [0.43, 0.35, 0.76],
        [0.57, 0.45, 0.80],
        swatch::DARK_RED,
    );
    if board {
        for side in [On::Front(0.80), On::Back(0.76)] {
            for x in [[0.45, 0.49], [0.51, 0.55]] {
                mark(b, side, 0.004, &rect(x, [0.375, 0.425]), swatch::GOLD).lay(m, budget);
            }
        }
    }
    // 11. Two red lanterns under the lintel, each with a thin gold cap.
    for x in [0.39, 0.61] {
        let lantern = ball(BallTier::Ring).fit(
            b.point_at([x - 0.026, 0.37, 0.746]),
            b.point_at([x + 0.026, 0.44, 0.854]),
        );
        let glow = Look::Emissive(EmissiveMaterial::night(LANTERN_GLOW));
        m.try_add_solid(budget, lantern, swatch::RED, glow);
        add_box(
            m,
            budget,
            b,
            [x - 0.016, 0.44, 0.782],
            [x + 0.016, 0.455, 0.818],
            swatch::GOLD,
        );
    }
    if storey {
        // 12. Blank gold plaques on the upper storey, front and back.
        for side in [On::Front(0.70), On::Back(0.30)] {
            let plaque = rect([0.42, 0.58], [0.69, 0.75]);
            mark(b, side, 0.004, &plaque, swatch::GOLD).lay(m, budget);
        }
    }
    // 13. Two stone guardian blocks in front of the passage.
    for cx in [0.25, 0.75] {
        if let Some(plinth) = part(b, [cx - 0.045, 0.07, 0.85], [cx + 0.045, 0.16, 0.93]) {
            add(
                m,
                budget,
                taper_box([0.18; 4], true).fit_box(plinth),
                swatch::GREY,
            );
        }
        add_box(
            m,
            budget,
            b,
            [cx - 0.028, 0.16, 0.87],
            [cx + 0.028, 0.20, 0.91],
            swatch::GREY,
        );
    }
    // 14. Eight gold corner tips on the upturned corners of both roofs.
    let corners: [(f32, f32, f32); 8] = [
        (0.0, 0.0, 0.57),
        (1.0, 0.0, 0.57),
        (1.0, 1.0, 0.57),
        (0.0, 1.0, 0.57),
        (0.1, 0.08, 0.81),
        (0.9, 0.08, 0.81),
        (0.9, 0.92, 0.81),
        (0.1, 0.92, 0.81),
    ];
    for (cx, cz, cy) in corners {
        let sx = if cx < 0.5 { 1.0 } else { -1.0 };
        let sz = if cz < 0.5 { 1.0 } else { -1.0 };
        let x_in = cx + sx * 0.055;
        let z_in = cz + sz * 0.055;
        if let Some(tip) = part(
            b,
            [cx.min(x_in), cy - 0.005, cz.min(z_in)],
            [cx.max(x_in), cy + 0.03, cz.max(z_in)],
        ) {
            add(
                m,
                budget,
                taper_box([0.25; 4], true).fit_box(tip),
                swatch::GOLD,
            );
        }
    }
}
