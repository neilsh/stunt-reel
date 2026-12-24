//! A playground swing set for prop `0x3F42`: blue A-frames and a top beam, two plank seats and
//! a tyre swing hung on chrome ropes, ties, foot pads and beam end caps.

use crate::prelude::*;
use crate::solid::{Ends, SideShading, taper_box};

/// Builds the swing set into `m`, spending from `budget` in piece order, so the A-frames and
/// the top beam alone already fill the box on every axis at the floor budget.
pub(super) fn swing(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let [width, height, depth] = bounds.size();
    let at = |fx: f32, fy: f32, fz: f32| {
        [
            fx.mul_add(width, bounds.min()[0]),
            fy.mul_add(height, bounds.min()[1]),
            fz.mul_add(depth, bounds.min()[2]),
        ]
    };

    // The end caps are the widest thing at the top, so the beam sits just under the box top.
    let cap_half = 0.04f32.min(width / 12.0).min(depth / 10.0);
    let beam_half = 0.75 * cap_half;
    let beam_cy = 1.0 - cap_half / height;

    // Two A-frames, set in from the box sides so their foot pads and the beam's end caps stand
    // proud of them: legs splayed to an apex at the beam, ending inside it.
    let leg_half = 0.025f32.min(width / 12.0).min(depth / 12.0);
    let foot_fy = 0.02;
    let foot_fz = 0.08f32;
    let leg_x = 0.04f32.min(width / 8.0);
    let end_xs = [leg_x / width, 1.0 - leg_x / width];
    for fx_c in end_xs {
        for fz_foot in [foot_fz, 1.0 - foot_fz] {
            let [foot_x, foot_y, foot_z] = at(fx_c, foot_fy, fz_foot);
            let [apex_x, apex_y, apex_z] = at(fx_c, beam_cy, 0.5);
            let [dx, dy, dz] = [apex_x - foot_x, apex_y - foot_y, apex_z - foot_z];
            let len = (dx * dx + dy * dy + dz * dz).sqrt().max(1e-6);
            let top = [
                apex_x + dx / len * 0.01,
                apex_y + dy / len * 0.01,
                apex_z + dz / len * 0.01,
            ];
            let foot = [foot_x, foot_y, foot_z];
            m.try_add_solid(
                budget,
                Solid::beam(foot, top, [1.0, 0.0, 0.0], leg_half),
                swatch::BLUE,
                Look::Flat,
            );
        }
    }

    // The top beam along `x` at the apex, its ends inside the caps.
    let beam_end = 0.01 / width;
    let beam_centre = at(0.5, beam_cy, 0.5);
    m.try_add_solid(
        budget,
        Solid::beam(
            at(beam_end, beam_cy, 0.5),
            at(1.0 - beam_end, beam_cy, 0.5),
            [0.0, 0.0, 1.0],
            beam_half,
        ),
        swatch::BLUE,
        Look::Flat,
    );

    // The swings, evenly spaced under the beam. Every rope ends inside the beam and inside
    // its seat, so nothing floats.
    let rope_half = 0.006f32;
    // The two outer swings: chamfered plank seats on a pair of vertical ropes each.
    let seat_w = (0.26 / width).min(0.5);
    let seat_d = (0.14 / depth).min(0.6);
    let seat_t = (0.03 / height).min(0.2);
    let attach = 0.09 / width;
    for cx in [0.25f32, 0.75] {
        for side in [-1.0f32, 1.0] {
            m.try_add_solid(
                budget,
                Solid::beam(
                    at(cx + side * attach, 0.30, 0.5),
                    at(cx + side * attach, beam_cy, 0.5),
                    [1.0, 0.0, 0.0],
                    rope_half,
                ),
                swatch::CHROME,
                Look::Flat,
            );
        }
        m.try_add_solid(
            budget,
            taper_box([0.15; 4], true).fit(
                at(cx - seat_w / 2.0, 0.30 - seat_t / 2.0, 0.5 - seat_d / 2.0),
                at(cx + seat_w / 2.0, 0.30 + seat_t / 2.0, 0.5 + seat_d / 2.0),
            ),
            swatch::RED,
            Look::Flat,
        );
    }

    // The middle swing: a flat tyre (a closed sweep of a four-corner section round an
    // eight-corner path, outer diameter about 0.30 m) on three ropes from one beam point.
    let outer_r = 0.15f32.min(width * 0.24).min(depth * 0.42);
    let tube_r = outer_r * 0.3;
    let path_r = outer_r - tube_r;
    let [centre_x, centre_y, centre_z] = at(0.5, 0.28, 0.5);
    for degrees in [90.0f32, 210.0, 330.0] {
        let angle = degrees.to_radians();
        let (sin, cos) = angle.sin_cos();
        let on_tyre = [centre_x + path_r * cos, centre_y, centre_z + path_r * sin];
        m.try_add_solid(
            budget,
            Solid::beam(beam_centre, on_tyre, [1.0, 0.0, 0.0], rope_half),
            swatch::CHROME,
            Look::Flat,
        );
    }
    let path: Vec<_> = (0..8u32)
        .map(|k| {
            let angle = std::f32::consts::TAU * k as f32 / 8.0 + std::f32::consts::FRAC_PI_8;
            let (sin, cos) = angle.sin_cos();
            (
                [centre_x + path_r * cos, centre_y, centre_z + path_r * sin],
                1.0,
            )
        })
        .collect();
    let section = [[tube_r, 0.0], [0.0, tube_r], [-tube_r, 0.0], [0.0, -tube_r]];
    if let Ok(tyre) = Solid::sweep(
        &section,
        &path,
        [0.0, 1.0, 0.0],
        Ends::Closed,
        SideShading::Smooth,
    ) {
        m.try_add_solid(budget, tyre, swatch::TYRE, Look::Gouraud);
    }

    // A horizontal tie on each A-frame at `fy` 0.42, its ends buried in the legs there.
    let tie_half = 0.02f32.min(width / 12.0).min(depth / 12.0);
    let tie_t = (0.42 - foot_fy) / (beam_cy - foot_fy);
    let leg_fz = foot_fz + tie_t * (0.5 - foot_fz);
    let tie_inset = 0.016 / depth;
    for fx_c in end_xs {
        m.try_add_solid(
            budget,
            Solid::beam(
                at(fx_c, 0.42, leg_fz + tie_inset),
                at(fx_c, 0.42, 1.0 - leg_fz - tie_inset),
                [1.0, 0.0, 0.0],
                tie_half,
            ),
            swatch::BLUE,
            Look::Flat,
        );
    }

    // A flat foot pad under each leg, the leg's buried foot inside it.
    let pad_xw = (0.10 / width).min(0.4);
    let pad_zd = (0.20 / depth).min(0.6);
    let pad_top = (0.05 / height).min(0.2);
    for (fx0, fx1) in [(0.0f32, pad_xw), (1.0 - pad_xw, 1.0)] {
        for (fz0, fz1) in [(0.0f32, pad_zd), (1.0 - pad_zd, 1.0)] {
            m.try_add_solid(
                budget,
                taper_box([0.0; 4], true).fit(at(fx0, 0.0, fz0), at(fx1, pad_top, fz1)),
                swatch::GREY,
                Look::Flat,
            );
        }
    }

    // A chunky cap on each end of the top beam, its top the top of the box.
    let cap_x = (0.04 / width).min(0.1);
    let cap_fy = (2.0 * cap_half) / height;
    let cap_fz = cap_half / depth;
    for (fx0, fx1) in [(0.0f32, cap_x), (1.0 - cap_x, 1.0)] {
        m.try_add_solid(
            budget,
            taper_box([0.0; 4], true).fit(
                at(fx0, 1.0 - cap_fy, 0.5 - cap_fz),
                at(fx1, 1.0, 0.5 + cap_fz),
            ),
            swatch::YELLOW,
            Look::Flat,
        );
    }

    // Paint all over, so no level face draws as water or lawn in the modern look.
    m.ground(GroundKind::Plain, |_| true);
}
