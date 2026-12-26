//! Island superstructure for carrier sections: towers, funnels, guns and cranes.

use super::Kind;
use super::geom::{
    Dims, add, boxm, glass, interp, light, rodm, spon_centre, spon_stations, taperm,
};
use crate::parts::mark::Mark;
use crate::prelude::*;
use crate::solid::SideShading;

/// A boxy warship-style bridge island: deckhouse, bridge block, an overhanging
/// platform with one dark window strip, a flag bridge, mast, crossarms and radar.
/// Returns the deckhouse top, where a funnel may sit (the whole carrier).
pub(super) fn bridge_island(
    m: &mut Model,
    budget: &mut Budget,
    d: Dims,
    zc: f32,
    lean: bool,
) -> f32 {
    let cx = spon_centre(d);
    let head = (d.h - d.spon_top).max(0.2);
    let at = |share: f32| d.spon_top + head * share;
    let hx = (1.3f32).min(d.spon_w * 0.4).max(0.3);
    let lz = if lean {
        (d.l * 0.115).clamp(0.7, 12.0)
    } else {
        (d.l * 0.16).clamp(1.5, 3.2)
    };
    let house_zc = if lean { zc + d.l * 0.09 } else { zc };
    let (y_house, y_block, y_platform, y_flag) = (at(0.15), at(0.36), at(0.46), at(0.58));
    let boxy = |lo: [f32; 3], hi: [f32; 3], colour: Colour| taperm(lo, hi, [0.0; 4], colour);
    add(
        m,
        budget,
        boxy(
            [cx - hx, d.spon_top, house_zc - lz],
            [cx + hx, y_house, house_zc + lz],
            light(),
        ),
    );
    let block_zc = zc + lz * 0.28;
    add(
        m,
        budget,
        boxy(
            [cx - hx * 0.82, y_house, block_zc - lz * 0.75],
            [cx + hx * 0.82, y_block, block_zc + lz * 0.75],
            light().lighter(0.04),
        ),
    );
    let plat_hx = (hx * 0.98).min(d.spon_w * 0.49).max(hx * 0.9);
    let (px0, px1) = (cx - plat_hx, cx + plat_hx);
    let (pz0, pz1) = (block_zc - lz * 0.85, block_zc + lz * 0.85);
    let mut platform = boxy([px0, y_block, pz0], [px1, y_platform, pz1], light());
    if !lean {
        // The window strip is painted on all four platform walls at the same heights
        // the proud glass box stood at, laid inside the platform piece so `try_add`
        // pays for both together.
        let (gy0, gy1) = (y_block + (y_platform - y_block) * 0.3, y_platform - 0.05);
        let gh = gy1 - gy0;
        let wall = |frame: FaceFrame| Mark {
            frame,
            reach: 0.01,
            ring: vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
            colour: glass(),
            look: None,
        };
        for frame in [
            // `-x` wall.
            FaceFrame {
                o: [px0, gy0, pz0],
                u: [0.0, 0.0, pz1 - pz0],
                v: [0.0, gh, 0.0],
            },
            // `+x` wall.
            FaceFrame {
                o: [px1, gy0, pz1],
                u: [0.0, 0.0, -(pz1 - pz0)],
                v: [0.0, gh, 0.0],
            },
            // `+z` wall.
            FaceFrame {
                o: [px0, gy0, pz1],
                u: [px1 - px0, 0.0, 0.0],
                v: [0.0, gh, 0.0],
            },
            // `-z` wall.
            FaceFrame {
                o: [px1, gy0, pz0],
                u: [-(px1 - px0), 0.0, 0.0],
                v: [0.0, gh, 0.0],
            },
        ] {
            wall(frame).lay(&mut platform, &mut Budget(u32::MAX));
        }
    }
    add(m, budget, platform);
    let mast_base = if lean {
        y_platform
    } else {
        let flag_zc = block_zc + lz * 0.12;
        add(
            m,
            budget,
            boxy(
                [cx - hx * 0.55, y_platform, flag_zc - lz * 0.5],
                [cx + hx * 0.55, y_flag, flag_zc + lz * 0.5],
                light().lighter(0.04),
            ),
        );
        y_flag
    };
    let mz = if lean { block_zc } else { block_zc + lz * 0.12 };
    let mut mast = Model::new();
    let dark = swatch::BLACK;
    rodm(&mut mast, d, [cx, mast_base, mz], [cx, d.h, mz], 0.05, dark);
    let arms: &[(f32, f32)] = if lean {
        &[(0.5, 0.95)]
    } else {
        &[(0.45, 0.95), (0.75, 0.6)]
    };
    for &(share, half) in arms {
        let cy = mast_base + (d.h - mast_base) * share;
        let half = half.min(d.spon_w * 0.3);
        rodm(
            &mut mast,
            d,
            [cx - half, cy, mz],
            [cx + half, cy, mz],
            0.035,
            dark,
        );
    }
    add(m, budget, mast);
    if !lean {
        let cy = mast_base + (d.h - mast_base) * 0.62;
        let half = (0.65f32).min(d.spon_w * 0.35);
        add(
            m,
            budget,
            boxm(
                [cx - half, cy - 0.28, mz - 0.05],
                [cx + half, cy + 0.28, mz + 0.05],
                swatch::GREY.lighter(0.2),
            ),
        );
    }
    y_house
}

/// A straight-sided, cut-cornered funnel elongated along z, raked a little toward
/// `-z`, with a black cap. `lean` (the whole carrier) leaves the body uncapped at
/// its foot to save triangles.
pub(super) fn funnel(
    m: &mut Model,
    budget: &mut Budget,
    d: Dims,
    zc: f32,
    base: f32,
    top: f32,
    lean: bool,
) {
    let cx = spon_centre(d);
    let hx = (0.85f32).min(d.spon_w * 0.3).max(0.25);
    let hz = (hx * 2.0).min(d.l * 0.22).max(0.5);
    let height = (top - base).max(0.1);
    let rake = (height * 0.1).min(0.55);
    let cap_h = ((height * 0.2).clamp(0.3, 0.9)).min(height * 0.5);
    let ring = |y: f32, shift: f32, ex: f32, ez: f32| -> Vec<[f32; 3]> {
        let (x0, x1) = (cx - hx - ex, cx + hx + ex);
        let (z0, z1) = (zc - hz - ez + shift, zc + hz + ez + shift);
        let (cutx, cutz) = (hx * 0.5, hz * 0.16);
        vec![
            [x0, y, z0 + cutz],
            [x0 + cutx, y, z0],
            [x1 - cutx, y, z0],
            [x1, y, z0 + cutz],
            [x1, y, z1 - cutz],
            [x1 - cutx, y, z1],
            [x0 + cutx, y, z1],
            [x0, y, z1 - cutz],
        ]
    };
    let cap_y = top - cap_h;
    let mid_shift = -rake * ((cap_y - base) / height);
    let body_caps = if lean { Caps::Neither } else { Caps::Start };
    let mut piece = Model::new();
    if let Ok(solid) = Solid::loft(
        &[ring(base, 0.0, 0.0, 0.0), ring(cap_y, mid_shift, 0.0, 0.0)],
        body_caps,
        SideShading::Faceted,
    ) {
        piece.add(solid, swatch::NAVY_GREY.lighter(0.4), Look::Flat);
    }
    if let Ok(solid) = Solid::loft(
        &[
            ring(cap_y, mid_shift, 0.06, 0.06),
            ring(top, -rake, 0.06, 0.06),
        ],
        Caps::End,
        SideShading::Faceted,
    ) {
        piece.add(solid, swatch::BLACK, Look::Flat);
    }
    add(m, budget, piece);
}

/// A low deckhouse on the sponson centred on `zc`, returning its top.
pub(super) fn deckhouse(m: &mut Model, budget: &mut Budget, d: Dims, zc: f32, hz: f32) -> f32 {
    let cx = spon_centre(d);
    let hx = (1.7f32).min(d.spon_w * 0.46).max(0.3);
    let top = d.spon_top + (d.h - d.spon_top).max(0.2) * 0.2;
    add(
        m,
        budget,
        taperm(
            [cx - hx, d.spon_top, zc - hz],
            [cx + hx, top, zc + hz],
            [0.03, 0.03, 0.03, 0.03],
            light().lighter(0.05),
        ),
    );
    top
}

/// A faceted twin gun mount, about 2.4 m across and 1.2 m high, its barrels
/// angled up and out past the turret toward `aim` (+1 is `+z`, -1 is `-z`).
/// `raised` steps the mount on a small deckhouse.
pub(super) fn gun(
    m: &mut Model,
    budget: &mut Budget,
    d: Dims,
    kind: Kind,
    t: f32,
    aim: f32,
    raised: bool,
) {
    let width = interp(&spon_stations(kind, d), t);
    if width < 0.9 {
        return;
    }
    let cx = spon_centre(d);
    let zc = t * d.l / 2.0;
    let hx = (1.2f32).min(width * 0.42).max(0.25);
    let hz = (1.3f32).min(d.l * 0.18).max(0.35);
    let headroom = (d.h - d.spon_top).max(0.2);
    let step = if raised {
        (headroom * 0.25).min(0.55)
    } else {
        0.0
    };
    let base = d.spon_top + step;
    let turret_h = (headroom - step).clamp(0.3, 1.2);
    let top = base + turret_h;
    let mut piece = Model::new();
    if step > 0.05 {
        piece.push(taperm(
            [cx - hx - 0.18, d.spon_top, zc - hz - 0.18],
            [cx + hx + 0.18, base, zc + hz + 0.18],
            [0.05; 4],
            light(),
        ));
    }
    piece.push(taperm(
        [cx - hx, base, zc - hz],
        [cx + hx, top, zc + hz],
        [0.22; 4],
        swatch::GREY.lighter(0.18),
    ));
    let by = top - 0.3;
    for off in [-0.26f32, 0.26] {
        let start = [cx - hx + 0.15, by, zc + off * hz];
        let end = [
            (start[0] - 0.8).max(-d.w / 2.0 + 0.12),
            start[1] + 0.45,
            (start[2] + aim * 1.05).clamp(-d.l / 2.0 + 0.12, d.l / 2.0 - 0.12),
        ];
        rodm(&mut piece, d, start, end, 0.06, swatch::BLACK);
    }
    add(m, budget, piece);
}

/// A small lattice crane at share `t` of the length, its tip at the box top.
pub(super) fn crane(m: &mut Model, budget: &mut Budget, d: Dims, kind: Kind, t: f32) {
    let width = interp(&spon_stations(kind, d), t);
    let cx = spon_centre(d);
    let zc = t * d.l / 2.0;
    let (dx, dz) = (
        (0.6f32).min(width * 0.2).max(0.15),
        (0.8f32).min(d.l * 0.12).max(0.25),
    );
    let tip = [cx, d.h, zc];
    let corners = [
        [cx - dx, d.spon_top, zc - dz],
        [cx + dx, d.spon_top, zc - dz],
        [cx + dx, d.spon_top, zc + dz],
        [cx - dx, d.spon_top, zc + dz],
    ];
    let mut piece = Model::new();
    let dark = swatch::NAVY_GREY.darker(0.15);
    for corner in corners {
        rodm(&mut piece, d, corner, tip, 0.045, dark);
    }
    let mid = corners.map(|c| {
        [
            f32::midpoint(c[0], tip[0]),
            f32::midpoint(c[1], tip[1]),
            f32::midpoint(c[2], tip[2]),
        ]
    });
    for (a, b) in mid.iter().zip(mid.iter().cycle().skip(1)).take(mid.len()) {
        rodm(&mut piece, d, *a, *b, 0.03, dark);
    }
    rodm(
        &mut piece,
        d,
        [cx, d.h - 0.3, zc - dz],
        [cx, d.h - 0.3, zc + dz],
        0.035,
        dark,
    );
    add(m, budget, piece);
}

/// The hangar door panel and frame on the `-x` hull side.
///
/// The grey frame plate really stands out (a 50 mm panel proud of the hull, 0.18 m
/// past the door on every side), so it stays a solid. The dark door was a slab 60 mm
/// proud of that plate, and the 20 mm grey centre strip a 15 mm slab 20 mm proud of
/// the door face in the frame's own grey: both are paint, a dark doorway with a
/// painted centre seam on the plate's front face, so both are decals there. The door
/// is laid in the two segments either side of the seam, so no two decals overlap.
pub(super) fn hangar(m: &mut Model, budget: &mut Budget, d: Dims) {
    let half = d.w / 2.0 * 0.82;
    let x = -half;
    let (y0, y1) = (d.bot * 0.28, d.bot * 0.92);
    let (z0, z1) = (-d.l * 0.3, d.l * 0.3);
    let mut piece = boxm(
        [x - 0.06, y0 - 0.18, z0 - 0.18],
        [x - 0.01, y1 + 0.18, z1 + 0.18],
        swatch::NAVY_GREY.lighter(0.12),
    );
    let face_x = x - 0.06;
    let seam = |za: f32, zb: f32, colour: Colour| Mark {
        frame: FaceFrame {
            o: [face_x, y0, za],
            u: [0.0, 0.0, zb - za],
            v: [0.0, y1 - y0, 0.0],
        },
        reach: 0.01,
        ring: vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
        colour,
        look: None,
    };
    let door = swatch::BLACK.lighter(0.06);
    let strip = swatch::NAVY_GREY.lighter(0.12);
    for mark in [
        seam(z0, -0.08, door),
        seam(-0.08, 0.08, strip),
        seam(0.08, z1, door),
    ] {
        mark.lay(&mut piece, &mut Budget(u32::MAX));
    }
    add(m, budget, piece);
}
