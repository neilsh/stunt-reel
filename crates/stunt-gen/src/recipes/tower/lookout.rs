//! The open lookout tower (#3464).

use super::{add, add_box, bar, ribbon, skin};
use crate::prelude::*;
use crate::solid::facing;

/// Builds it into `m`, filling `b`, within `budget`.
pub(super) fn build(b: Box3, budget: &mut Budget, m: &mut Model) {
    /// Height share of the deck floor's top: films stand actors on it, keep it.
    const DECK_TOP: f32 = 0.69;
    /// Height share of the roof eaves.
    const EAVES: f32 = 0.90;
    /// Height share where the legs meet the deck skirt.
    const LEG_TOP: f32 = 0.65;
    /// A leg centre's share in from the box side, at the floor and at the deck.
    const LEG_IN: [f32; 2] = [0.07, 0.12];
    /// Corner signs in ring order.
    const SIGNS: [[f32; 2]; 4] = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];
    /// Outward face normals in ring order, as `[x, z]`.
    const NORMALS: [[f32; 2]; 4] = [[0.0, -1.0], [1.0, 0.0], [0.0, 1.0], [-1.0, 0.0]];

    let width = b.width();
    let axis = b.point_at([0.5, 0.0, 0.5]);
    // A leg centre's share in from the side at height share `y`, clamped at the deck.
    let leg_in = |y: f32| {
        let t = (y / LEG_TOP).clamp(0.0, 1.0);
        LEG_IN[0] + (LEG_IN[1] - LEG_IN[0]) * t
    };
    // The four leg centres at height share `y`.
    let legs = |y: f32| -> [[f32; 3]; 4] {
        let c = leg_in(y);
        SIGNS.map(|[sx, sz]| {
            b.point_at([
                if sx < 0.0 { c } else { 1.0 - c },
                y,
                if sz < 0.0 { c } else { 1.0 - c },
            ])
        })
    };
    // A square ring at height share `y`, inset `inset` shares from the box sides.
    let ring = |y: f32, inset: f32| -> [[f32; 3]; 4] {
        SIGNS.map(|[sx, sz]| {
            b.point_at([
                if sx < 0.0 { inset } else { 1.0 - inset },
                y,
                if sz < 0.0 { inset } else { 1.0 - inset },
            ])
        })
    };

    // 1. Four slightly splayed legs.
    let mut legs_solid = Solid::default();
    // A leaning leg's end is square to it, so it starts a little up to stay above the floor.
    for (foot, head) in legs(0.001).into_iter().zip(legs(LEG_TOP)) {
        legs_solid.append(bar(foot, head, width * 0.028));
    }
    add(m, budget, legs_solid, swatch::DARK_WOOD);

    // 2. The deck slab, floor top at 0.69, over a wider darker skirt.
    add_box(
        m,
        budget,
        b,
        [0.05, 0.645, 0.05],
        [0.95, 0.67, 0.95],
        swatch::DARK_WOOD.darker(0.25),
    );
    add_box(
        m,
        budget,
        b,
        [0.06, 0.67, 0.06],
        [0.94, DECK_TOP, 0.94],
        swatch::WOOD,
    );

    // 3. A bell-cast pyramid roof: a shallow eave skirt, then the steeper peak to the box top.
    let eaves = ring(EAVES, 0.0);
    let band_top = ring(0.915, 0.055);
    let mut eave_edge = skin(eaves, band_top, axis);
    eave_edge.append(facing(&eaves, [0.0, -1.0, 0.0]));
    add(m, budget, eave_edge, swatch::OCHRE.darker(0.3));
    let break_ring = ring(0.94, 0.24);
    let apex = b.point_at([0.5, 1.0, 0.5]);
    add(m, budget, skin(band_top, break_ring, axis), swatch::OCHRE);
    let mut peak = Solid::default();
    for (k, &p) in break_ring.iter().enumerate() {
        let q = break_ring[(k + 1) % 4];
        let mid = [
            f32::midpoint(p[0], q[0]) - axis[0],
            1.0,
            f32::midpoint(p[2], q[2]) - axis[2],
        ];
        peak.append(facing(&[p, q, apex], mid));
    }
    add(m, budget, peak, swatch::OCHRE.darker(0.15));

    // 4. Four roof posts, deck to eaves, at the deck's corners.
    let mut posts = Solid::default();
    for p in ring(DECK_TOP, 0.13) {
        let top = [p[0], b.point_at([0.5, EAVES + 0.005, 0.5])[1], p[2]];
        posts.append(bar(p, top, width * 0.016));
    }
    add(m, budget, posts, swatch::DARK_WOOD);

    // 5. A railed deck, top rail at about 0.76, gapped on the +z side for the ladder.
    let rail_path: [[f32; 2]; 6] = [
        [0.62, 0.92],
        [0.92, 0.92],
        [0.92, 0.08],
        [0.08, 0.08],
        [0.08, 0.92],
        [0.38, 0.92],
    ];
    let at_deck = |xz: [f32; 2], y: f32| b.point_at([xz[0], y, xz[1]]);
    let mut railing = Solid::default();
    let mut post_at = rail_path.to_vec();
    post_at.extend([[0.92, 0.5], [0.5, 0.08], [0.08, 0.5]]);
    for xz in post_at {
        railing.append(bar(at_deck(xz, DECK_TOP), at_deck(xz, 0.76), width * 0.009));
    }
    for pair in rail_path.windows(2) {
        let [a, c] = pair else { continue };
        for y in [0.722, 0.752] {
            railing.append(bar(at_deck(*a, y), at_deck(*c, y), width * 0.009));
        }
    }
    add(m, budget, railing, swatch::WOOD.darker(0.15));

    // 6. Two X-braced bays on every face, parted by a horizontal girt at mid height.
    let mut braces = Solid::default();
    for (low_y, high_y) in [(0.03, 0.34), (0.34, 0.63)] {
        let (low, high) = (legs(low_y), legs(high_y));
        for (k, [nx, nz]) in NORMALS.into_iter().enumerate() {
            let next = (k + 1) % 4;
            for (p, q) in [(low[k], high[next]), (low[next], high[k])] {
                braces.append(ribbon(p, q, [nx, 0.0, nz], width * 0.011));
            }
        }
    }
    let girt = legs(0.34);
    for k in 0..4 {
        braces.append(bar(girt[k], girt[(k + 1) % 4], width * 0.014));
    }
    add(m, budget, braces, swatch::DARK_WOOD.darker(0.15));

    // 7. A ladder up the +z face, leaning with it, from the floor to the deck gap.
    let ladder_at = |x: f32, y: f32| b.point_at([x, y, 1.0 - leg_in(y) + 0.05]);
    let mut ladder = Solid::default();
    for x in [0.425, 0.575] {
        ladder.append(bar(
            ladder_at(x, 0.01),
            ladder_at(x, DECK_TOP),
            width * 0.012,
        ));
    }
    for rung in 0..8 {
        let y = 0.08 + rung as f32 * 0.07;
        ladder.append(bar(ladder_at(0.425, y), ladder_at(0.575, y), width * 0.008));
    }
    add(m, budget, ladder, swatch::DARK_WOOD);

    // 8. Four concrete footings under the legs.
    for [sx, sz] in SIGNS {
        let (cx, cz) = (
            if sx < 0.0 { LEG_IN[0] } else { 1.0 - LEG_IN[0] },
            if sz < 0.0 { LEG_IN[0] } else { 1.0 - LEG_IN[0] },
        );
        add_box(
            m,
            budget,
            b,
            [cx - 0.055, 0.0, cz - 0.055],
            [cx + 0.055, 0.035, cz + 0.055],
            swatch::CONCRETE,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::FitMode;
    use stunt_core::world::OpenModelMesh;

    /// The row's own box, about 1.06 m square by 2.66 m tall.
    const SIZE: [f32; 3] = [1.06, 2.66, 1.06];

    /// The mesh built at `budget`, unstretched in the box's own metres.
    fn mesh(budget: u32) -> OpenModelMesh {
        let site = Site {
            size: SIZE,
            seed: 0,
            budget,
        };
        let b = site.box3().expect("a box");
        let mut m = Model::new();
        build(b, &mut site.budget(), &mut m);
        m.finish_with(SIZE, FitMode::Exact)
    }

    /// Every corner of every triangle in `colour`.
    fn corners(mesh: &OpenModelMesh, colour: Colour) -> Vec<[f32; 3]> {
        mesh.triangles
            .iter()
            .zip(&mesh.corner_colours)
            .filter(|(_, c)| c[0] == colour.0)
            .flat_map(|((t, _), _)| *t)
            .collect()
    }

    #[test]
    fn the_deck_floor_top_is_at_069_of_the_height() {
        let points = corners(&mesh(760), swatch::WOOD);
        assert!(!points.is_empty(), "no deck slab");
        let top = points.iter().map(|p| p[1]).fold(f32::MIN, f32::max);
        assert!(
            (top / SIZE[1] - 0.69).abs() < 0.005,
            "deck top at {} of the height",
            top / SIZE[1]
        );
    }

    #[test]
    fn the_roof_reaches_all_four_sides_and_the_top() {
        let built = mesh(760);
        let mut points = corners(&built, swatch::OCHRE);
        points.extend(corners(&built, swatch::OCHRE.darker(0.3)));
        points.extend(corners(&built, swatch::OCHRE.darker(0.15)));
        assert!(!points.is_empty(), "no roof");
        let edge = |axis: usize, pick: fn(f32, f32) -> f32| {
            points
                .iter()
                .map(|p| p[axis])
                .reduce(pick)
                .expect("a corner")
        };
        let half = SIZE[0] / 2.0;
        assert!((edge(0, f32::min) + half).abs() < 0.01, "-x side");
        assert!((edge(0, f32::max) - half).abs() < 0.01, "+x side");
        assert!((edge(2, f32::min) + half).abs() < 0.01, "-z side");
        assert!((edge(2, f32::max) - half).abs() < 0.01, "+z side");
        assert!(
            (edge(1, f32::max) - SIZE[1]).abs() < 0.01,
            "roof apex below the box top"
        );
    }

    #[test]
    fn nothing_stands_over_the_middle_of_the_deck() {
        let all = mesh(760);
        for (t, _) in &all.triangles {
            for p in t {
                let share = |v: f32, extent: f32| v / extent + 0.5;
                let over_deck = p[1] > 0.695 * SIZE[1] && p[1] < 0.895 * SIZE[1];
                let central = (0.2..0.8).contains(&share(p[0], SIZE[0]))
                    && (0.2..0.8).contains(&share(p[2], SIZE[2]));
                assert!(
                    !(over_deck && central),
                    "corner {p:?} stands over the deck's middle"
                );
            }
        }
    }

    #[test]
    fn budget_760_draws_what_a_large_budget_draws() {
        let at_row = mesh(760).triangles.len();
        let whole = mesh(100_000).triangles.len();
        assert_eq!(at_row, whole, "a piece is dropped at budget 760");
        assert!(at_row <= 760, "{at_row} triangles over the row budget");
    }
}
