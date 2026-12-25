//! A pool water slide: a stair up to a railed platform at the `-z` end, a blue
//! chute with white lips flowing down in an S to a full-width splash tray at `+z`, held up on
//! braced grey stilts.

use crate::prelude::*;
use crate::solid::taper_box;

/// Builds the water slide into `m`, spending from `budget` in piece order, so the splash tray,
/// platform posts, top rail, deck and first tread alone already fill the box on every axis at
/// the floor budget.
pub(super) fn water_slide(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let [width, height, depth] = bounds.size();
    let at = |fx: f32, fy: f32, fz: f32| {
        [
            fx.mul_add(width, bounds.min()[0]),
            fy.mul_add(height, bounds.min()[1]),
            fz.mul_add(depth, bounds.min()[2]),
        ]
    };
    let hx = |metres: f32| metres / width;
    let hy = |metres: f32| metres / height;
    let hz = |metres: f32| metres / depth;

    // The splash tray base first: full width, on the floor, at the `+z` end. Its rim walls and
    // water come later; the base is what fills `x`, the floor and `z` here.
    m.try_add_solid(
        budget,
        taper_box([0.05, 0.05, 0.07, 0.07], true).fit(at(0.0, 0.0, 0.82), at(1.0, 0.07, 1.0)),
        swatch::WHITE,
        Look::Flat,
    );

    // Four platform posts from the floor to just under the top rail, at the deck corners.
    let post_half = 0.028f32;
    for fx in [0.07f32, 0.93] {
        for fz in [0.16f32, 0.25] {
            m.try_add_solid(
                budget,
                Solid::beam(
                    at(fx, 0.0, fz),
                    at(fx, 0.97, fz),
                    [0.0, 0.0, 1.0],
                    post_half,
                ),
                swatch::CHROME,
                Look::Flat,
            );
        }
    }

    // The back top rail, its top the top of the box, its ends over the back posts.
    m.try_add_solid(
        budget,
        taper_box([0.0, 0.0, 0.15, 0.15], true).fit(
            at(0.02, 0.94, 0.16 - hz(0.035)),
            at(0.98, 1.0, 0.16 + hz(0.035)),
        ),
        swatch::CHROME,
        Look::Flat,
    );

    // The platform deck, resting on the posts (they pass through it).
    m.try_add_solid(
        budget,
        taper_box([0.04, 0.04, 0.04, 0.04], true).fit(at(0.03, 0.62, 0.14), at(0.97, 0.68, 0.28)),
        swatch::GREY,
        Look::Flat,
    );

    // Five flat stair treads climbing from the `-z` face of the box to the deck; the first
    // tread fills `z` at the floor budget.
    let treads = [
        (0.12f32, 0.0f32, 0.05f32),
        (0.24, 0.035, 0.085),
        (0.36, 0.07, 0.12),
        (0.48, 0.105, 0.155),
        (0.60, 0.14, 0.19),
    ];
    for (top, fz0, fz1) in treads {
        m.try_add_solid(
            budget,
            taper_box([0.06, 0.06, 0.10, 0.10], true)
                .fit(at(0.20, top - hy(0.07), fz0), at(0.80, top, fz1)),
            swatch::WOOD,
            Look::Flat,
        );
    }

    // The chute: short sloped segments along an S profile that drops steeply, flattens, rises
    // over one gentle hump and runs out into the tray. Each segment extends a little past its
    // stations so neighbours bury their ends in each other at the bends.
    let stations = [
        (0.23f32, 0.675f32),
        (0.29, 0.605),
        (0.345, 0.52),
        (0.40, 0.435),
        (0.455, 0.375),
        (0.51, 0.345),
        (0.56, 0.35),
        (0.615, 0.365),
        (0.675, 0.30),
        (0.735, 0.225),
        (0.795, 0.165),
        (0.855, 0.12),
    ];
    let chute_lo = at(0.235, 0.0, 0.0)[0];
    let chute_hi = at(0.765, 0.0, 0.0)[0];
    let lip = 0.008f32;
    let segments: Vec<([f32; 2], [f32; 2])> = stations
        .windows(2)
        .map(|w| {
            let (a, b) = (
                w.first().copied().unwrap_or((0.0, 0.0)),
                w.get(1).copied().unwrap_or((0.0, 0.0)),
            );
            let ((za, ya), (zb, yb)) = (a, b);
            let slope = (yb - ya) / (zb - za);
            let ext_a = hz(0.045);
            let ext_b = hz(0.045);
            (
                [za - ext_a, zb + ext_b],
                [ya + slope * -ext_a, yb + slope * ext_b],
            )
        })
        .collect();
    for &(span, tops) in &segments {
        let ([za, zb], [ta, tb]) = (
            span.map(|fz| fz.mul_add(depth, bounds.min()[2])),
            tops.map(|fy| fy.mul_add(height, bounds.min()[1])),
        );
        m.try_add_solid(
            budget,
            Solid::sloped_slab(
                SlopeAxis::Z,
                [za, zb],
                [chute_lo, chute_hi],
                [ta, tb],
                0.045,
            ),
            swatch::BLUE,
            Look::Flat,
        );
    }
    // Raised white lips along both edges of every chute segment, inset a few millimetres from
    // the chute's side faces so no lip face is coplanar with a blue one, sunk into the slab,
    // and ending short of the segment ends so no lip end face is flush with a chute end face.
    for &(span, tops) in &segments {
        let ([za, zb], [ya, yb]) = (span, tops);
        let slope = (yb - ya) / (zb - za);
        let inset = hz(0.055);
        let [ta, tb] = [
            (ya + slope * inset).mul_add(height, bounds.min()[1]) + 0.055,
            (yb - slope * inset).mul_add(height, bounds.min()[1]) + 0.055,
        ];
        let lip_span = [
            (za + inset).mul_add(depth, bounds.min()[2]),
            (zb - inset).mul_add(depth, bounds.min()[2]),
        ];
        for across in [
            [chute_lo + lip, chute_lo + 0.055],
            [chute_hi - 0.055, chute_hi - lip],
        ] {
            m.try_add_solid(
                budget,
                Solid::sloped_slab(SlopeAxis::Z, lip_span, across, [ta, tb], 0.08),
                swatch::WHITE,
                Look::Flat,
            );
        }
    }
    // The chute is blue plastic, not a pool: its level faces are plain ground.
    m.ground(GroundKind::Plain, |c| c == swatch::BLUE.0);

    // Slim grey stilts under the chute: a pair of posts and a saddle beam at three stations,
    // X braces between each pair, long braces along each side, and a foot pad under each post.
    // Every post top ends inside its saddle and the chute slab above it.
    let stilt_stations = [(0.40f32, 0.435f32), (0.56, 0.35), (0.72, 0.244)];
    for &(fz, top) in &stilt_stations {
        m.try_add_solid(
            budget,
            taper_box([0.05, 0.05, 0.05, 0.05], true).fit(
                at(0.26, top - hy(0.09), fz - hz(0.035)),
                at(0.74, top - hy(0.005), fz + hz(0.035)),
            ),
            swatch::GREY,
            Look::Flat,
        );
        for fx in [0.30f32, 0.70] {
            m.try_add_solid(
                budget,
                Solid::beam(
                    at(fx, 0.0, fz),
                    at(fx, top - hy(0.015), fz),
                    [1.0, 0.0, 0.0],
                    0.022,
                ),
                swatch::GREY,
                Look::Flat,
            );
            m.try_add_solid(
                budget,
                taper_box([0.12, 0.12, 0.12, 0.12], true).fit(
                    at(fx - hx(0.055), 0.0, fz - hz(0.055)),
                    at(fx + hx(0.055), hy(0.035), fz + hz(0.055)),
                ),
                swatch::GREY,
                Look::Flat,
            );
        }
        // An X across the pair, its ends buried in the posts.
        for (fy0, fy1) in [(0.05f32, top - hy(0.05))] {
            for (fx0, fx1) in [(0.30f32, 0.70f32), (0.70, 0.30)] {
                m.try_add_solid(
                    budget,
                    Solid::beam(at(fx0, fy0, fz), at(fx1, fy1, fz), [0.0, 0.0, 1.0], 0.013),
                    swatch::GREY,
                    Look::Flat,
                );
            }
        }
    }
    // Long braces along each side between neighbouring stilt pairs, ends inside the posts.
    for fx in [0.30f32, 0.70] {
        for ((fz0, fz1), (fy0, fy1)) in [
            ((0.40f32, 0.56f32), (0.20f32, 0.18f32)),
            ((0.56, 0.72), (0.18, 0.13)),
        ] {
            m.try_add_solid(
                budget,
                Solid::beam(at(fx, fy0, fz0), at(fx, fy1, fz1), [1.0, 0.0, 0.0], 0.013),
                swatch::GREY,
                Look::Flat,
            );
        }
    }

    // The splash tray's rim: side walls and an end wall in the same white as its base, sunk
    // into the base so the joins are buried rather than flush.
    for fx0_fx1 in [(0.0f32, hx(0.06)), (1.0 - hx(0.06), 1.0)] {
        m.try_add_solid(
            budget,
            taper_box([0.0, 0.0, 0.05, 0.05], true)
                .fit(at(fx0_fx1.0, hy(0.05), 0.82), at(fx0_fx1.1, 0.12, 1.0)),
            swatch::WHITE,
            Look::Flat,
        );
    }
    m.try_add_solid(
        budget,
        taper_box([0.05, 0.05, 0.0, 0.05], true)
            .fit(at(0.0, hy(0.05), 1.0 - hz(0.06)), at(1.0, 0.125, 1.0)),
        swatch::WHITE,
        Look::Flat,
    );
    // The water in the tray, standing proud of the tray floor inside the rim and swallowing
    // the chute's run-out end.
    m.try_add_solid(
        budget,
        taper_box([0.04, 0.04, 0.04, 0.04], true).fit(
            at(hx(0.07), hy(0.03), 0.80),
            at(1.0 - hx(0.07), hy(0.15), 1.0 - hz(0.07)),
        ),
        swatch::WATER,
        Look::Flat,
    );
    m.ground(GroundKind::Water, |c| c == swatch::WATER.0);

    // Stair stringers under the treads, from inside the first tread up into the deck.
    for fx in [0.23f32, 0.77] {
        m.try_add_solid(
            budget,
            Solid::beam(
                at(fx, hy(0.035), 0.004),
                at(fx, 0.62, 0.165),
                [1.0, 0.0, 0.0],
                0.024,
            ),
            swatch::CHROME,
            Look::Flat,
        );
    }
    // Stair hand rails on balusters, rising to newel posts at the deck edge.
    for fx in [0.20f32, 0.80] {
        m.try_add_solid(
            budget,
            Solid::beam(
                at(fx, 0.40, 0.015),
                at(fx, 0.99, 0.175),
                [1.0, 0.0, 0.0],
                0.018,
            ),
            swatch::CHROME,
            Look::Flat,
        );
        for (fz, tread_top, rail_fy) in [(0.04f32, 0.155f32, 0.49f32), (0.11, 0.47, 0.765)] {
            m.try_add_solid(
                budget,
                Solid::beam(
                    at(fx, tread_top, fz),
                    at(fx, rail_fy + hy(0.01), fz),
                    [0.0, 0.0, 1.0],
                    0.012,
                ),
                swatch::CHROME,
                Look::Flat,
            );
        }
        m.try_add_solid(
            budget,
            Solid::beam(
                at(fx, 0.66, 0.155),
                at(fx, 0.97, 0.155),
                [0.0, 0.0, 1.0],
                0.02,
            ),
            swatch::CHROME,
            Look::Flat,
        );
    }

    // The platform's side and front rails: top rails just under the back rail, a mid rail down
    // each side, and short front rails from the front posts in to the chute lips.
    for fx in [0.07f32, 0.93] {
        m.try_add_solid(
            budget,
            taper_box([0.0, 0.0, 0.05, 0.05], true).fit(
                at(fx - hx(0.025), 0.94, 0.12),
                at(fx + hx(0.025), 0.99, 0.285),
            ),
            swatch::CHROME,
            Look::Flat,
        );
        m.try_add_solid(
            budget,
            Solid::beam(
                at(fx, 0.82, 0.14),
                at(fx, 0.82, 0.27),
                [1.0, 0.0, 0.0],
                0.014,
            ),
            swatch::CHROME,
            Look::Flat,
        );
    }
    for (fx0, fx1) in [(hx(0.055), 0.235f32), (0.765, 1.0 - hx(0.055))] {
        m.try_add_solid(
            budget,
            taper_box([0.0, 0.0, 0.12, 0.12], true).fit(
                at(fx0, 0.94, 0.25 - hz(0.025)),
                at(fx1, 0.99, 0.25 + hz(0.025)),
            ),
            swatch::CHROME,
            Look::Flat,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_overlap::coplanar_colour_overlaps;
    use crate::testing::corners_in;
    use stunt_core::world::OpenModelMesh;

    const SIZE: [f32; 3] = [0.85, 1.50, 4.34];

    fn mesh_at(budget: u32) -> OpenModelMesh {
        let bounds = Box3::try_new([0.0, 0.0, 0.0], SIZE).expect("a box");
        let mut m = Model::new();
        water_slide(bounds, &mut Budget(budget), &mut m);
        m.finish(SIZE)
    }

    #[test]
    fn no_flickering_faces() {
        let mesh = mesh_at(1110);
        assert_eq!(
            coplanar_colour_overlaps(&mesh, 1e-4),
            Vec::<String>::new(),
            "no two colours share a plane"
        );
    }

    #[test]
    fn every_piece_is_drawn_at_1110() {
        assert_eq!(
            mesh_at(1110).triangles.len(),
            mesh_at(10000).triangles.len(),
            "the full model fits in 1110 triangles"
        );
    }

    #[test]
    fn the_chute_descends_over_a_hump_into_the_tray() {
        let mesh = mesh_at(1110);
        let blue = corners_in(&mesh, swatch::BLUE);
        assert!(!blue.is_empty(), "the blue chute");
        let band_top = |centre: f32, half: f32| {
            blue.iter()
                .filter(|p| (p[2] - centre).abs() < half)
                .map(|p| p[1])
                .fold(f32::NEG_INFINITY, f32::max)
        };
        // High at the platform end, low at the run-out, with the hump crest above the dip
        // before it.
        assert!(band_top(-0.91, 0.30) > 0.85, "chute starts high");
        assert!(band_top(1.55, 0.30) < 0.35, "chute runs out low");
        assert!(
            band_top(0.50, 0.20) > band_top(0.04, 0.18),
            "a gentle hump after the dip"
        );
    }

    #[test]
    fn the_tray_water_spans_the_width() {
        let mesh = mesh_at(1110);
        let water = corners_in(&mesh, swatch::WATER);
        assert!(!water.is_empty(), "the tray water");
        let span = |axis: usize| {
            let lo = water.iter().map(|p| p[axis]).fold(f32::INFINITY, f32::min);
            let hi = water
                .iter()
                .map(|p| p[axis])
                .fold(f32::NEG_INFINITY, f32::max);
            hi - lo
        };
        assert!(span(0) > 0.80 * SIZE[0], "water spans the tray width");
        assert!(span(1) > 0.05, "water has depth");
    }
}
