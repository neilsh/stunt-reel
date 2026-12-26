//! American-football goalposts for prop `0x037F`: a yellow crossbar and uprights on a forked
//! stem, a blue padded base with a white band, and a red ribbon at the top of each upright.

use crate::parts::mark::rect;
use crate::prelude::*;
use crate::solid::{BottomCap, PrismSpec, SideShading, prism, taper_box};

/// Builds the goalposts into `m`, spending from `budget` in piece order, so the crossbar, the
/// uprights and the central post alone already fill the box on every axis at the floor budget.
pub(super) fn goalposts(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let [width, height, depth] = bounds.size();
    let at = |fx: f32, fy: f32, fz: f32| {
        [
            fx.mul_add(width, bounds.min()[0]),
            fy.mul_add(height, bounds.min()[1]),
            fz.mul_add(depth, bounds.min()[2]),
        ]
    };
    let octagon = |lo: [f32; 3], hi: [f32; 3]| {
        Box3::try_new(lo, hi).map(|b| {
            prism(PrismSpec {
                sides: 8,
                top_radius: 1.0,
                phase_radians: std::f32::consts::FRAC_PI_8,
                side_shading: SideShading::Faceted,
                bottom_cap: BottomCap::Capped,
            })
            .fit_box(b)
        })
    };

    // The crossbar first: full reach on `x` and `z`, about 0.10 m thick, at `fy` 0.30.
    let half_thick = (0.05 / height).min(0.10);
    let cross_lo = 0.30 - half_thick;
    let cross_hi = 0.30 + half_thick;
    m.try_add_solid(
        budget,
        taper_box([0.0; 4], true).fit(at(0.0, cross_lo, 0.0), at(1.0, cross_hi, 1.0)),
        swatch::YELLOW,
        Look::Flat,
    );

    // The uprights, outer faces at the box edges, about 0.10 m wide at the foot and half that
    // at the top, from the crossbar to the top of the box.
    let upright_w = (0.10 / width).min(0.25);
    for (fx0, fx1) in [(0.0, upright_w), (1.0 - upright_w, 1.0)] {
        m.try_add_solid(
            budget,
            taper_box([0.25; 4], true).fit(at(fx0, cross_lo, 0.0), at(fx1, 1.0, 1.0)),
            swatch::YELLOW,
            Look::Flat,
        );
    }

    // The forked stem: a tapered central post from the floor to `fy` 0.165, then two diagonal
    // struts up to the crossbar. The post is narrower than the pad below, so the pad hides it.
    let post_w = (0.12 / width).min(0.40);
    let post_d = (0.06 / depth).min(0.80);
    m.try_add_solid(
        budget,
        taper_box([0.25; 4], true).fit(
            at(0.5 - post_w / 2.0, 0.0, 0.5 - post_d / 2.0),
            at(0.5 + post_w / 2.0, 0.165, 0.5 + post_d / 2.0),
        ),
        swatch::YELLOW,
        Look::Flat,
    );
    let strut_half = 0.006 * height;
    for fx1 in [0.33f32, 0.67] {
        m.try_add_solid(
            budget,
            Solid::beam(
                at(0.5, 0.15, 0.5),
                at(fx1, 0.30, 0.5),
                [0.0, 0.0, 1.0],
                strut_half,
            ),
            swatch::YELLOW,
            Look::Flat,
        );
    }

    // The padded base: a capped 8-sided sleeve about 0.34 m wide and most of the depth, round the
    // central post from the floor to `fy` 0.17, with a white band painted near its top.
    let pad_w = (0.34 / width).min(0.80);
    let (pad_lo, pad_hi) = (
        at(0.5 - pad_w / 2.0, 0.0, 0.08),
        at(0.5 + pad_w / 2.0, 0.17, 0.92),
    );
    if let Ok(pad) = octagon(pad_lo, pad_hi) {
        let mut base = Model::new();
        base.add(pad, swatch::BLUE, Look::Flat);
        // One stripe per side face of the octagon, between `fy` 0.13 and 0.16.
        let [lo_x, _, lo_z] = pad_lo;
        let [hi_x, _, hi_z] = pad_hi;
        let centre = [f32::midpoint(lo_x, hi_x), f32::midpoint(lo_z, hi_z)];
        let half = [(hi_x - lo_x) / 2.0, (hi_z - lo_z) / 2.0];
        let band_y = at(0.5, 0.13, 0.5)[1];
        let band_h = at(0.5, 0.16, 0.5)[1] - band_y;
        // The prism's octagon stretched to the pad's box: its corners reach the box faces.
        let stretch = 1.0 / std::f32::consts::FRAC_PI_8.cos();
        let corner = |k: usize| {
            let angle = std::f32::consts::FRAC_PI_8 + std::f32::consts::TAU * k as f32 / 8.0;
            let (sin, cos) = angle.sin_cos();
            [
                centre[0] + cos * half[0] * stretch,
                centre[1] + sin * half[1] * stretch,
            ]
        };
        for k in 0..8usize {
            let a = corner(k);
            let b = corner(k + 1);
            let frame = FaceFrame {
                o: [a[0], band_y, a[1]],
                u: [0.0, band_h, 0.0],
                v: [b[0] - a[0], 0.0, b[1] - a[1]],
            };
            base.try_decal(
                &mut Budget(u32::MAX),
                &frame,
                0.003,
                &rect([0.0, 1.0], [0.015, 0.985]),
                swatch::WHITE,
            );
        }
        m.try_add(budget, base);
    }

    // A red ribbon at the top of each upright: a closed triangular prism, its vertical base
    // (share `fy` 0.93 to 1.0, about 0.35 m on the 5 m box) on the upright's centreline and its
    // tip pointing inward, thin in `z`.
    let reach = 0.30 / width;
    let centre_w = upright_w / 2.0;
    for sign in [1.0f32, -1.0] {
        let base_fx = 0.5 + sign * (0.5 - centre_w);
        let tip_fx = base_fx - sign * reach;
        let triangle = |fz: f32| {
            vec![
                at(base_fx, 0.93, fz),
                at(base_fx, 1.0, fz),
                at(tip_fx, 0.965, fz),
            ]
        };
        if let Ok(ribbon) = Solid::loft(
            &[triangle(0.35), triangle(0.65)],
            Caps::Both,
            SideShading::Faceted,
        ) {
            m.try_add_solid(budget, ribbon, swatch::RED, Look::Flat);
        }
    }

    // Paint all over, so no level face draws as water or lawn in the modern look.
    m.ground(GroundKind::Plain, |_| true);
}
