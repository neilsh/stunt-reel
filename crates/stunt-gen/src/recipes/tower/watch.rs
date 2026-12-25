//! The watch tower (#3464): an octagonal stone shaft under a night-lit lookout and a pointed teal roof.

use core::f32::consts::{FRAC_PI_8, TAU};

use super::{add, annulus, paint, ribbon, skin};
use crate::prelude::*;
use crate::solid::facing;

/// The roof's weathered green-teal copper; no swatch names this verdigris teal.
const TEAL: Colour = Colour::hex(0x3f_7a_6f);

/// Builds it into `m`, filling `b`, within `budget`.
pub(super) fn build(b: Box3, budget: &mut Budget, m: &mut Model) {
    let width = b.width();
    let axis = b.point_at([0.5, 0.0, 0.5]);
    let cos8 = FRAC_PI_8.cos();
    // An octagonal ring of circumradius `r` (share of the box) at height share `y`, flat faces to
    // the box sides.
    let ring = |r: f32, y: f32| -> [[f32; 3]; 8] {
        core::array::from_fn(|k| {
            let a = FRAC_PI_8 + TAU * k as f32 / 8.0;
            b.point_at([0.5 + r * a.cos(), y, 0.5 + r * a.sin()])
        })
    };
    // The shaft's circumradius (share) at height share `y`, above its plinth.
    let shaft_r = |y: f32| 0.26 + (0.185 - 0.26) * ((y - 0.05) / (0.78 - 0.05)).clamp(0.0, 1.0);

    // 1. The shaft: a plinth band, then one tapering reach to 0.78, capped both ends.
    let mut shaft = skin(ring(0.27, 0.0), ring(0.26, 0.05), axis);
    shaft.append(skin(
        ring(shaft_r(0.05), 0.05),
        ring(shaft_r(0.78), 0.78),
        axis,
    ));
    shaft.append(facing(&ring(0.27, 0.0), [0.0, -1.0, 0.0]));
    shaft.append(facing(&ring(shaft_r(0.78), 0.78), [0.0, 1.0, 0.0]));
    let has_shaft = add(m, budget, shaft, swatch::DESERT);

    // 2. The pointed roof: a flared eave band reaching the box sides at 0.885, a steeper fall to
    // the apex at the top, and a closed underside over the cab.
    let eave_r = 0.5 / cos8;
    let apex = b.point_at([0.5, 1.0, 0.5]);
    let mut roof = annulus(ring(0.34, 0.885), ring(eave_r, 0.885), false);
    roof.append(facing(&ring(0.34, 0.885), [0.0, -1.0, 0.0]));
    roof.append(skin(ring(eave_r, 0.885), ring(0.49, 0.898), axis));
    roof.append(skin(ring(0.49, 0.898), ring(0.12, 0.965), axis));
    let shoulder = ring(0.12, 0.965);
    for k in 0..8 {
        let (p, q) = (shoulder[k], shoulder[(k + 1) % 8]);
        let out = [
            f32::midpoint(p[0], q[0]) - axis[0],
            1.0,
            f32::midpoint(p[2], q[2]) - axis[2],
        ];
        roof.append(facing(&[p, q, apex], out));
    }
    let has_roof = add(m, budget, roof, TEAL);

    // 3. The corbelled gallery: a slope out from the shaft to a wider ledge at 0.78-0.80, its top
    // walking surface, and a low parapet round its outer edge.
    let mut ledge = skin(ring(0.188, 0.74), ring(0.325, 0.78), axis);
    ledge.append(skin(ring(0.325, 0.78), ring(0.335, 0.80), axis));
    ledge.append(annulus(ring(0.335, 0.80), ring(0.27, 0.80), true));
    add(m, budget, ledge, swatch::DESERT.darker(0.18));
    let (par_out_low, par_out_high) = (ring(0.325, 0.80), ring(0.325, 0.828));
    let (par_in_low, par_in_high) = (ring(0.305, 0.80), ring(0.305, 0.828));
    let mut parapet = skin(par_out_low, par_out_high, axis);
    parapet.append(annulus(par_in_high, par_out_high, true));
    for k in 0..8 {
        let next = (k + 1) % 8;
        let quad = [
            par_in_low[k],
            par_in_low[next],
            par_in_high[next],
            par_in_high[k],
        ];
        let mid = [
            f32::midpoint(quad[0][0], quad[2][0]) - axis[0],
            0.0,
            f32::midpoint(quad[0][2], quad[2][2]) - axis[2],
        ];
        parapet.append(facing(&quad, [-mid[0], 0.0, -mid[2]]));
    }
    add(m, budget, parapet, swatch::DESERT.darker(0.18));

    // 4. The lookout cab between ledge and eaves: sill and head bands, night-lit panes between
    // them, and a post at every corner.
    add(
        m,
        budget,
        skin(ring(0.27, 0.80), ring(0.265, 0.814), axis),
        swatch::DARK_WOOD,
    );
    m.try_add_solid(
        budget,
        skin(ring(0.265, 0.814), ring(0.268, 0.866), axis),
        swatch::GLASS.lighter(0.35),
        Look::NightLit,
    );
    add(
        m,
        budget,
        skin(ring(0.268, 0.866), ring(0.275, 0.88), axis),
        swatch::DARK_WOOD,
    );
    let mut posts = Solid::default();
    for (p, q) in ring(0.272, 0.802).into_iter().zip(ring(0.272, 0.878)) {
        let out = [p[0] - axis[0], 0.0, p[2] - axis[2]];
        posts.append(ribbon(p, q, out, width * 0.014));
    }
    add(m, budget, posts, swatch::DARK_WOOD);

    // 5. The red beacon: the roof's own tip painted red, and the lamp at the very top.
    let cap = ring(0.045, 0.987);
    for k in 0..8 {
        let (p, q) = (cap[k], cap[(k + 1) % 8]);
        let out = [
            f32::midpoint(p[0], q[0]) - axis[0],
            1.0,
            f32::midpoint(p[2], q[2]) - axis[2],
        ];
        if has_roof {
            paint(m, budget, &[p, q, apex], out, 0.03, swatch::RED);
        }
    }
    m.lamp(apex, 215);

    // 6. A door at the foot of the +z face, leaning with the plinth step, and three slit windows
    // up separate faces, clear of the door and of each other.
    let proud = 1.02;
    let door = [
        b.point_at([0.435, 0.0, 0.5 + 0.27 * cos8 * proud]),
        b.point_at([0.565, 0.0, 0.5 + 0.27 * cos8 * proud]),
        b.point_at([0.565, 0.16, 0.5 + shaft_r(0.16) * cos8 * proud]),
        b.point_at([0.435, 0.16, 0.5 + shaft_r(0.16) * cos8 * proud]),
    ];
    if has_shaft {
        let reach = 0.016 * b.width().max(b.length());
        paint(m, budget, &door, [0.0, 0.0, 1.0], reach, swatch::DARK_WOOD);
    }
    // `(face, y0, y1)`: 0 is +z, 1 is +x, 2 is -z.
    for (face, y0, y1) in [(0u32, 0.30, 0.40), (1, 0.48, 0.58), (2, 0.62, 0.70)] {
        let (a0, a1) = (shaft_r(y0) * cos8 * proud, shaft_r(y1) * cos8 * proud);
        let quad = match face {
            0 => [
                b.point_at([0.468, y0, 0.5 + a0]),
                b.point_at([0.532, y0, 0.5 + a0]),
                b.point_at([0.532, y1, 0.5 + a1]),
                b.point_at([0.468, y1, 0.5 + a1]),
            ],
            1 => [
                b.point_at([0.5 + a0, y0, 0.468]),
                b.point_at([0.5 + a0, y0, 0.532]),
                b.point_at([0.5 + a1, y1, 0.532]),
                b.point_at([0.5 + a1, y1, 0.468]),
            ],
            _ => [
                b.point_at([0.468, y0, 0.5 - a0]),
                b.point_at([0.532, y0, 0.5 - a0]),
                b.point_at([0.532, y1, 0.5 - a1]),
                b.point_at([0.468, y1, 0.5 - a1]),
            ],
        };
        let out = match face {
            0 => [0.0, 0.0, 1.0],
            1 => [1.0, 0.0, 0.0],
            _ => [0.0, 0.0, -1.0],
        };
        if has_shaft {
            let reach = 0.01 * b.width().max(b.length());
            paint(m, budget, &quad, out, reach, swatch::GLASS);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::FitMode;
    use stunt_core::world::{NIGHT_FACE_ENTRIES, OpenModelMesh};

    /// The row's own box: 1.22 m square by 5.49 m tall.
    const SIZE: [f32; 3] = [1.22, 5.49, 1.22];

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

    #[test]
    fn it_reaches_all_sides_the_floor_and_the_top() {
        for budget in [120, 340] {
            let points: Vec<[f32; 3]> = mesh(budget)
                .triangles
                .iter()
                .flat_map(|(t, _)| *t)
                .collect();
            assert!(!points.is_empty(), "empty at {budget}");
            for axis in 0..3 {
                let (want_lo, want_hi) = match axis {
                    1 => (0.0, SIZE[1]),
                    a => (-SIZE[a] / 2.0, SIZE[a] / 2.0),
                };
                let lo = points.iter().map(|p| p[axis]).fold(f32::MAX, f32::min);
                let hi = points.iter().map(|p| p[axis]).fold(f32::MIN, f32::max);
                assert!((lo - want_lo).abs() < 0.01, "{budget} axis {axis} lo {lo}");
                assert!((hi - want_hi).abs() < 0.01, "{budget} axis {axis} hi {hi}");
            }
        }
    }

    #[test]
    fn it_has_night_lit_panes_and_one_lamp_of_215_at_the_top() {
        let m = mesh(340);
        let lit = m
            .triangles
            .iter()
            .filter(|(_, paint)| *paint == NIGHT_FACE_ENTRIES[0])
            .count();
        assert_eq!(lit, 16, "the cab's eight night-lit panes");
        assert_eq!(m.lamps.len(), 1, "{:?}", m.lamps);
        let (at, index) = m.lamps[0];
        assert_eq!(index, 215);
        assert!(
            (at[1] - SIZE[1]).abs() < 0.01,
            "the lamp tops the box: {at:?}"
        );
        assert!(
            at[0].abs() < 0.01 && at[2].abs() < 0.01,
            "over the axis: {at:?}"
        );
    }

    #[test]
    fn budget_340_draws_what_a_large_budget_draws() {
        let at_row = mesh(340).triangles.len();
        let whole = mesh(100_000).triangles.len();
        assert_eq!(at_row, whole, "a piece is dropped at budget 340");
        assert!(at_row <= 340, "{at_row} triangles over the row budget");
        eprintln!("watch tower at 340: {at_row} tris");
    }
}
