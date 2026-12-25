//! A golf hole over a low mound: fairway, raised green, bunker and flag.

use super::Layout;
use crate::parts::rock::prism;
use crate::prelude::*;
use crate::solid::{facet, facing};

/// The height profile along `q`: `[q, h]` shares, the flat 0.016 being the 0.08 m ground lift.
const PROFILE: &[[f32; 2]] = &[
    [0.00, 0.50],
    [0.08, 0.76],
    [0.20, 1.00],
    [0.30, 1.00],
    [0.42, 0.62],
    [0.52, 0.22],
    [0.60, 0.016],
    [0.70, 0.016],
    [0.80, 0.016],
    [0.90, 0.016],
    [1.00, 0.016],
];

/// Dark mown fairway green; local, darker than the grass swatches so the markings show.
const FAIRWAY_A: Colour = Colour::hex(0x27_50_1a);
/// Slightly lighter mown fairway green; local, so alternate bands read as mowing stripes.
const FAIRWAY_B: Colour = Colour::hex(0x2c_58_1d);
/// Light putting-surface green; local, picked by eye to stand out from the fairway.
const PUTTING_GREEN: Colour = Colour::hex(0x4a_8a_30);
/// Dark cup interior; local, not pure black, so it reads as a hole in grass.
const CUP_DARK: Colour = Colour::hex(0x20_26_1c);

/// The point at plan shares `[p, q]` and height share `h` in box `b`.
fn at(b: Box3, p: f32, q: f32, h: f32) -> [f32; 3] {
    b.point_at([1.0 - p, h, q])
}

/// The profile height share at `q`, linearly interpolated between breakpoints.
fn profile_at(q: f32) -> f32 {
    let q = q.clamp(0.0, 1.0);
    for pair in PROFILE.windows(2) {
        let (Some(&[q0, h0]), Some(&[q1, h1])) = (pair.first(), pair.get(1)) else {
            continue;
        };
        if q <= q1 {
            let t = if q1 > q0 { (q - q0) / (q1 - q0) } else { 0.0 };
            return h0 + (h1 - h0) * t.clamp(0.0, 1.0);
        }
    }
    PROFILE.last().map_or(0.016, |&[_q, h]| h)
}

/// The height share `metres` above the profile at `q`, never leaving the box.
fn draped(b: Box3, q: f32, metres: f32) -> f32 {
    let lift = if b.height() > 0.0 {
        metres / b.height()
    } else {
        0.0
    };
    (profile_at(q) + lift).min(1.0)
}

/// Pushes one upward-wound triangle of `corners` onto `solid`, dropping zero-area faces.
fn push_up(solid: &mut Solid, corners: [[f32; 3]; 3]) {
    let n = facet(corners);
    if n[0] * n[0] + n[1] * n[1] + n[2] * n[2] < 1e-12 {
        return;
    }
    let mut tri = corners;
    if n[1] < 0.0 {
        tri.swap(1, 2);
    }
    let base = u32::try_from(solid.verts.len()).unwrap_or(u32::MAX);
    solid.verts.extend(tri);
    solid.faces.push(crate::solid::Face {
        v: [base, base + 1, base + 2],
        smooth: false,
    });
}

/// The bunker: a hexagon about `[0.24, 0.565]`, touching the `p = 0` side, and its rim.
fn bunker_ring(spread: [f32; 2]) -> [[f32; 2]; 6] {
    std::array::from_fn(|k| {
        let (sin, cos) = (std::f32::consts::TAU * k as f32 / 6.0).sin_cos();
        [
            0.24 + 0.24 * spread[0] * cos,
            0.565 + 0.0425 * spread[1] * sin,
        ]
    })
}

/// The dark cup disc of radius `radius_m` at `[p, q]`.
fn cup(b: Box3, p: f32, q: f32, radius_m: f32, budget: &mut Budget, m: &mut Model) {
    let [width, _, length] = b.size();
    let radii = [
        radius_m / width.max(f32::MIN_POSITIVE),
        radius_m / length.max(f32::MIN_POSITIVE),
    ];
    super::mark(b, &super::octagon([p, q], radii, 0.0), CUP_DARK, budget, m);
}

/// Pushes the upward quad `a`-`b`-`c`-`d` (in row order) onto `solid`.
fn push_quad(solid: &mut Solid, a: [f32; 3], bb: [f32; 3], c: [f32; 3], d: [f32; 3]) {
    push_up(solid, [a, bb, c]);
    push_up(solid, [a, c, d]);
}

/// The fairway over the profile: mown bands, one per profile step, in two alternating greens,
/// with walls down to the ground along both long sides and the low-`q` end.
fn fairway(b: Box3) -> Model {
    let mut m = Model::new();
    for (band, pair) in PROFILE.windows(2).enumerate() {
        let (Some(&[q0, h0]), Some(&[q1, h1])) = (pair.first(), pair.get(1)) else {
            continue;
        };
        let mut solid = Solid::default();
        let (a, c) = (at(b, 0.0, q0, h0), at(b, 1.0, q1, h1));
        let (bb, d) = (at(b, 1.0, q0, h0), at(b, 0.0, q1, h1));
        push_up(&mut solid, [a, bb, c]);
        push_up(&mut solid, [a, c, d]);
        for (p, out) in [(0.0, [1.0, 0.0, 0.0]), (1.0, [-1.0, 0.0, 0.0])] {
            let wall = [
                at(b, p, q0, 0.0),
                at(b, p, q1, 0.0),
                at(b, p, q1, h1),
                at(b, p, q0, h0),
            ];
            solid.append(facing(&wall, out));
        }
        if band == 0 {
            let end = [
                at(b, 0.0, q0, 0.0),
                at(b, 1.0, q0, 0.0),
                at(b, 1.0, q0, h0),
                at(b, 0.0, q0, h0),
            ];
            solid.append(facing(&end, [0.0, 0.0, -1.0]));
        }
        let colour = if band % 2 == 0 { FAIRWAY_A } else { FAIRWAY_B };
        m.add(solid, colour, Look::Flat);
    }
    m
}

/// Draws the golf hole `layout` names in `b`.
pub(super) fn draw(b: Box3, layout: Layout, budget: &mut Budget, m: &mut Model) {
    match layout {
        Layout::Tee => tee(b, budget, m),
        Layout::Ridge => ridge(b, budget, m),
        Layout::Berm => berm(b, budget, m),
    }
}

/// The ridge height share at `[p, q]`: the ridge runs from `(0.25, 0.5, 0.52)` to
/// `(0.75, 0.5, 1.0)`, falling to `h = 0` at every box side, with a small deterministic bump
/// that vanishes on the sides and on the ridge line itself.
fn ridge_height(p: f32, q: f32) -> f32 {
    let (p, q) = (p.clamp(0.0, 1.0), q.clamp(0.0, 1.0));
    let ridge_p = if p < 0.25 {
        p / 0.25 * 0.52
    } else if p <= 0.75 {
        0.52 + (p - 0.25) / 0.5 * 0.48
    } else {
        1.0 - (p - 0.75) / 0.25
    };
    let q_fac = (1.0 - (q - 0.5).abs() * 2.0).clamp(0.0, 1.0);
    let bump = 0.018
        * (p * 9.0 + 1.7).sin()
        * (q * 11.0 + 0.6).sin()
        * (p * std::f32::consts::PI).sin()
        * (q * std::f32::consts::PI).sin()
        * ((q - 0.5) * 2.0).powi(2);
    (ridge_p * q_fac + bump).clamp(0.0, 1.0)
}

/// The two lobes of the ridge's bunker: each a plan centre and its radii.
const RIDGE_BUNKER: [([f32; 2], [f32; 2]); 2] =
    [([0.76, 0.13], [0.17, 0.085]), ([0.69, 0.27], [0.12, 0.075])];

/// The ridged strip: a grid over the full box falling from the ridge at `q = 0.5` to `h = 0`
/// at every side, in mown bands by `q`, with a two-lobed sand bunker, a pond with reeds, and tufts.
fn ridge(b: Box3, budget: &mut Budget, m: &mut Model) {
    const ROWS: &[f32] = &[0.0, 1.0 / 6.0, 1.0 / 3.0, 0.5, 2.0 / 3.0, 5.0 / 6.0, 1.0];
    const COLS: &[f32] = &[0.0, 0.125, 0.25, 0.375, 0.5, 0.625, 0.75, 0.875, 1.0];
    let grid: Vec<Vec<[f32; 3]>> = ROWS
        .iter()
        .map(|&q| {
            COLS.iter()
                .map(|&p| at(b, p, q, ridge_height(p, q)))
                .collect()
        })
        .collect();
    let mut ground = Model::new();
    for (band, pair) in grid.windows(2).enumerate() {
        let (Some(lo), Some(hi)) = (pair.first(), pair.get(1)) else {
            continue;
        };
        let mut solid = Solid::default();
        for col in 0..COLS.len().saturating_sub(1) {
            let (Some(&a), Some(&bb), Some(&c), Some(&d)) =
                (lo.get(col), lo.get(col + 1), hi.get(col + 1), hi.get(col))
            else {
                continue;
            };
            push_quad(&mut solid, a, bb, c, d);
        }
        let colour = if band % 2 == 0 { FAIRWAY_A } else { FAIRWAY_B };
        ground.add(solid, colour, Look::Flat);
    }

    if !m.try_add(budget, ground) {
        return;
    }
    let s = super::fit_scale(b, [15.0, 45.0]);
    m.ground(GroundKind::Grass, |c| c == FAIRWAY_A.0 || c == FAIRWAY_B.0);

    let turn = std::f32::consts::FRAC_PI_8;
    for (centre, radii) in RIDGE_BUNKER {
        let sand = super::octagon(centre, radii, turn);
        super::mark(b, &sand, swatch::SAND, budget, m);
    }
    m.ground(GroundKind::Sand, |c| c == swatch::SAND.0);
    let pond = super::octagon([0.36, 0.46], [0.13, 0.055], turn);
    super::mark(b, &pond, swatch::WATER, budget, m);
    m.ground(GroundKind::Water, |c| c == swatch::WATER.0);
    // A cart path across the far half of the strip.
    for ring in [
        [[0.0, 0.70], [0.45, 0.76], [0.45, 0.785], [0.0, 0.725]],
        [[0.45, 0.76], [1.0, 0.68], [1.0, 0.705], [0.45, 0.785]],
    ] {
        super::mark(b, &ring, swatch::GREY, budget, m);
    }

    // Short reeds beside the pond, standing on the ridge surface.
    for &(p, q) in &[(0.22, 0.42), (0.53, 0.44), (0.30, 0.34)] {
        let reed =
            Solid::cone(0.05 * s, 0.0, 0.55 * s, 4).translate(at(b, p, q, ridge_height(p, q)));
        m.try_add_solid(budget, reed, swatch::FOLIAGE_DARK, Look::Flat);
    }

    // A few rough-grass tufts on the lower slopes.
    for &(p, q, radius, height) in &[
        (0.15, 0.20, 0.18, 0.34),
        (0.85, 0.75, 0.16, 0.30),
        (0.90, 0.25, 0.20, 0.40),
    ] {
        let tuft =
            Solid::cone(radius * s, 0.0, height * s, 4).translate(at(b, p, q, ridge_height(p, q)));
        m.try_add_solid(budget, tuft, swatch::FOLIAGE_DARK, Look::Flat);
    }
}

/// The berm height profile along `q`: `[q, h]` shares, the flat 0.016 being the 0.08 m lift.
const BERM_PROFILE: &[[f32; 2]] = &[
    [0.00, 0.00],
    [0.075, 1.00],
    [0.235, 1.00],
    [0.53, 0.016],
    [1.00, 0.016],
];

/// The berm profile height share at `q`, linearly interpolated between breakpoints.
fn berm_profile_at(q: f32) -> f32 {
    let q = q.clamp(0.0, 1.0);
    for pair in BERM_PROFILE.windows(2) {
        let (Some(&[q0, h0]), Some(&[q1, h1])) = (pair.first(), pair.get(1)) else {
            continue;
        };
        if q <= q1 {
            let t = if q1 > q0 { (q - q0) / (q1 - q0) } else { 0.0 };
            return h0 + (h1 - h0) * t.clamp(0.0, 1.0);
        }
    }
    BERM_PROFILE.last().map_or(0.016, |&[_q, h]| h)
}

/// The chamfered west edge at `q`: `p` starts at 0.2 when `q = 0`, reaching `p = 0` at `q = 0.3`.
fn berm_p_start(q: f32) -> f32 {
    if q < 0.3 { 0.2 * (1.0 - q / 0.3) } else { 0.0 }
}

/// The berm height share at `[p, q]`: the profile along `q`, tapered to `h = 0` at `p = 0`
/// over `p` 0..0.2 and held at `h = 0` on the chamfer edge `(0, 0.3)` to `(0.2, 0)`.
fn berm_height(p: f32, q: f32) -> f32 {
    let (p, q) = (p.clamp(0.0, 1.0), q.clamp(0.0, 1.0));
    let west = (p / 0.2).clamp(0.0, 1.0);
    let chamfer = if q < 0.3 {
        ((p - berm_p_start(q)) / 0.1).clamp(0.0, 1.0)
    } else {
        1.0
    };
    berm_profile_at(q) * west * chamfer
}

/// The sand strip on the berm's flat ground, as two convex rings: it widens to the full
/// width at `q = 0.70`.
const BERM_SAND: [&[[f32; 2]]; 2] = [
    &[[0.0, 0.48], [0.2, 0.70], [0.0, 0.70]],
    &[
        [0.0, 0.70],
        [1.0, 0.70],
        [1.0, 0.775],
        [0.2, 1.0],
        [0.0, 0.775],
    ],
];

/// The berm with a sand strip behind it: the profile along `q` extruded across `p`, chamfered
/// at the `p = 0` end, cut vertical at `p = 1`, in mown bands; a sand strip, a putting surface
/// with cup, pin and flag, and tufts are laid on it.
fn berm(b: Box3, budget: &mut Budget, m: &mut Model) {
    const ROWS: &[f32] = &[0.0, 0.075, 0.235, 0.38, 0.53, 0.70, 0.85, 1.0];
    const COLS: &[f32] = &[0.0, 0.06, 0.16, 0.38, 0.58, 0.78, 0.92, 1.0];
    let grid: Vec<Vec<[f32; 3]>> = ROWS
        .iter()
        .map(|&q| {
            let p_start = berm_p_start(q);
            COLS.iter()
                .map(|&t| {
                    let p = p_start + t * (1.0 - p_start);
                    at(b, p, q, berm_height(p, q))
                })
                .collect()
        })
        .collect();
    let mut ground = Model::new();
    for (band, pair) in grid.windows(2).enumerate() {
        let (Some(lo), Some(hi)) = (pair.first(), pair.get(1)) else {
            continue;
        };
        let mut solid = Solid::default();
        for col in 0..COLS.len().saturating_sub(1) {
            let (Some(&a), Some(&bb), Some(&c), Some(&d)) =
                (lo.get(col), lo.get(col + 1), hi.get(col + 1), hi.get(col))
            else {
                continue;
            };
            push_quad(&mut solid, a, bb, c, d);
        }
        // The p = 1 end is a vertical cut down to the ground.
        let (Some(q_node), Some(q_next)) = (ROWS.get(band).copied(), ROWS.get(band + 1).copied())
        else {
            continue;
        };
        if let (Some(&top_lo), Some(&top_hi)) = (lo.last(), hi.last()) {
            let wall = [
                top_lo,
                at(b, 1.0, q_node, 0.0),
                at(b, 1.0, q_next, 0.0),
                top_hi,
            ];
            solid.append(facing(&wall, [-1.0, 0.0, 0.0]));
        }
        let colour = if band % 2 == 0 { FAIRWAY_A } else { FAIRWAY_B };
        ground.add(solid, colour, Look::Flat);
    }
    if !m.try_add(budget, ground) {
        return;
    }
    m.ground(GroundKind::Grass, |c| c == FAIRWAY_A.0 || c == FAIRWAY_B.0);

    let s = super::fit_scale(b, [35.0, 15.0]);

    for ring in BERM_SAND {
        super::mark(b, ring, swatch::SAND, budget, m);
    }
    m.ground(GroundKind::Sand, |c| c == swatch::SAND.0);

    let (cup_p, cup_q) = (0.8, 0.51);
    let surface = super::octagon([cup_p, cup_q], [0.18, 0.035], std::f32::consts::FRAC_PI_8);
    super::mark(b, &surface, PUTTING_GREEN, budget, m);
    m.ground(GroundKind::Grass, |c| c == PUTTING_GREEN.0);
    cup(b, cup_p, cup_q, 0.9 * s, budget, m);

    // The pin stands on the berm at the cup, its rise a share of the height left above it.
    let base = at(b, cup_p, cup_q, berm_height(cup_p, cup_q));
    let rise = (b.max()[1] - base[1]) * 0.62;
    let pin = Solid::cylinder(0.22 * s, rise, 4).translate(base);
    m.try_add_solid(budget, pin, swatch::WHITE, Look::Flat);

    let top = base[1] + rise;
    let fly_m = (3.4 * s)
        .min(0.10 * b.width())
        .min((b.max()[0] - base[0]).max(0.0));
    let hoist_top = [base[0], top - 0.04 * rise, base[2]];
    let hoist_bottom = [base[0], top - 0.52 * rise, base[2]];
    let fly = [base[0] + fly_m, top - 0.28 * rise, base[2]];
    let flag = facing(&[hoist_top, hoist_bottom, fly], [0.0, 0.0, 1.0]).two_sided();
    m.try_add_solid(budget, flag, swatch::YELLOW, Look::Flat);

    // A few rough-grass tufts on the flat ground and lower slope.
    for &(p, q, radius, height) in &[
        (0.30, 0.62, 0.18, 0.34),
        (0.35, 0.45, 0.16, 0.30),
        (0.92, 0.88, 0.20, 0.40),
    ] {
        let tuft =
            Solid::cone(radius * s, 0.0, height * s, 4).translate(at(b, p, q, berm_height(p, q)));
        m.try_add_solid(budget, tuft, swatch::FOLIAGE_DARK, Look::Flat);
    }
}

/// A golf hole on the long strip: a full-width mound at the low-`q` end with the putting
/// surface on its crest, flat mown fairway beyond, a sand bunker touching the `p = 0` side,
/// and a cup, pin and yellow flag on the flat part; tee markers and rough tufts if paid for.
fn tee(b: Box3, budget: &mut Budget, m: &mut Model) {
    let grassed = m.try_add(budget, fairway(b));
    if !grassed {
        return;
    }
    m.ground(GroundKind::Grass, |c| c == FAIRWAY_A.0 || c == FAIRWAY_B.0);

    let top_green = super::octagon([0.5, 0.24], [0.36, 0.07], std::f32::consts::FRAC_PI_4);
    super::mark(b, &top_green, PUTTING_GREEN, budget, m);

    let rim_colour = swatch::SAND.darker(0.18);
    super::mark(b, &bunker_ring([1.18, 1.35]), rim_colour, budget, m);
    super::mark(b, &bunker_ring([1.0, 1.0]), swatch::SAND, budget, m);
    m.ground(GroundKind::Sand, |c| {
        c == swatch::SAND.0 || c == rim_colour.0
    });

    let (cup_p, cup_q) = (0.72, 0.65);
    let s = super::fit_scale(b, [19.9, 74.7]);
    let flag_green = super::octagon([cup_p, cup_q], [0.22, 0.052], std::f32::consts::FRAC_PI_8);
    super::mark(b, &flag_green, PUTTING_GREEN, budget, m);
    m.ground(GroundKind::Grass, |c| c == PUTTING_GREEN.0);
    cup(b, cup_p, cup_q, s, budget, m);

    // The pin stands on the profile at the cup, rising 4.4 m through the disc.
    let base = at(b, cup_p, cup_q, profile_at(cup_q));
    let rise = (b.max()[1] - base[1]).min(4.4);
    let pin = Solid::cylinder(0.22 * s, rise, 4).translate(base);
    m.try_add_solid(budget, pin, swatch::WHITE, Look::Flat);

    let top = base[1] + rise;
    let k = rise / 4.4;
    let hoist_top = [base[0], top - 0.05 * k, base[2]];
    let hoist_bottom = [base[0], top - 2.1 * k, base[2]];
    let fly = [base[0] + 3.4 * s.min(k), top - 1.05 * k, base[2]];
    let flag = facing(&[hoist_top, hoist_bottom, fly], [0.0, 0.0, 1.0]).two_sided();
    m.try_add_solid(budget, flag, swatch::YELLOW, Look::Flat);

    // Two small white tee markers on the mound near q = 0.04.
    for &p in &[0.38, 0.62] {
        let foot = draped(b, 0.04, 0.0);
        let top_h = foot
            + if b.height() > 0.0 {
                0.22 / b.height()
            } else {
                0.0
            };
        let outline = [
            [p - 0.012, 0.036],
            [p + 0.012, 0.036],
            [p + 0.012, 0.044],
            [p - 0.012, 0.044],
        ];
        m.try_add_solid(
            budget,
            prism(b, &outline, foot, top_h.min(1.0)),
            swatch::WHITE,
            Look::Flat,
        );
    }

    // Short rough-grass tufts along the p = 1 edge of the flat part.
    for &(p, q, radius, height) in &[
        (0.94, 0.70, 0.18, 0.34),
        (0.97, 0.79, 0.16, 0.30),
        (0.93, 0.88, 0.20, 0.40),
        (0.96, 0.96, 0.17, 0.36),
    ] {
        let tuft =
            Solid::cone(radius * s, 0.0, height * s, 4).translate(at(b, p, q, profile_at(q)));
        m.try_add_solid(budget, tuft, swatch::FOLIAGE_DARK, Look::Flat);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build(budget: u32) -> Model {
        let site = Site {
            size: [20.0, 5.0, 75.0],
            seed: 7,
            budget,
        };
        let b = site.box3().expect("a box");
        let mut m = Model::new();
        draw(b, Layout::Tee, &mut Budget(budget), &mut m);
        m
    }

    fn build_layout(layout: Layout, size: [f32; 3], budget: u32) -> Model {
        let site = Site {
            size,
            seed: 7,
            budget,
        };
        let b = site.box3().expect("a box");
        let mut m = Model::new();
        draw(b, layout, &mut Budget(budget), &mut m);
        m
    }

    fn assert_fills_box(m: &Model, size: [f32; 3]) {
        let site = Site {
            size,
            seed: 7,
            budget: 2000,
        };
        let b = site.box3().expect("a box");
        let bounds = m.bounds().expect("bounds");
        for axis in 0..3 {
            assert!(
                (bounds.min()[axis] - b.min()[axis]).abs() < 1e-4,
                "axis {axis} min {} vs {}",
                bounds.min()[axis],
                b.min()[axis]
            );
            assert!(
                (bounds.max()[axis] - b.max()[axis]).abs() < 1e-4,
                "axis {axis} max {} vs {}",
                bounds.max()[axis],
                b.max()[axis]
            );
        }
    }

    #[test]
    fn ridge_whole_at_250_and_berm_whole_at_310_match_2000_and_fill_the_box() {
        let ridge_at_250 = build_layout(Layout::Ridge, [15.0, 2.8, 45.0], 250);
        let ridge_at_2500 = build_layout(Layout::Ridge, [15.0, 2.8, 45.0], 2000);
        assert_eq!(ridge_at_250.tris(), ridge_at_2500.tris(), "ridge tris");
        assert!(
            ridge_at_250.tris() <= 250,
            "ridge tris {} over budget",
            ridge_at_250.tris()
        );
        assert!(ridge_at_250.tris() > 0, "ridge: nothing drawn");
        assert_fills_box(&ridge_at_250, [15.0, 2.8, 45.0]);

        for size in [[35.0, 2.3, 15.0], [15.0, 3.0, 58.0]] {
            let berm_at_310 = build_layout(Layout::Berm, size, 310);
            let berm_at_2000 = build_layout(Layout::Berm, size, 2000);
            assert_eq!(
                berm_at_310.tris(),
                berm_at_2000.tris(),
                "berm tris at {size:?}"
            );
            assert!(
                berm_at_310.tris() <= 310,
                "berm tris {} over budget at {size:?}",
                berm_at_310.tris()
            );
            assert!(berm_at_310.tris() > 0, "berm: nothing drawn at {size:?}");
            assert_fills_box(&berm_at_310, size);
        }
    }

    #[test]
    fn whole_at_470_matches_the_count_at_2000_and_fills_the_box() {
        let at_470 = build(470);
        let at_2000 = build(2000);
        assert_eq!(at_470.tris(), at_2000.tris(), "tris at 470 vs 2000");
        assert!(at_470.tris() <= 470, "tris {} over budget", at_470.tris());
        assert!(at_470.tris() > 0, "nothing drawn");
        let site = Site {
            size: [20.0, 5.0, 75.0],
            seed: 7,
            budget: 470,
        };
        let b = site.box3().expect("a box");
        let bounds = at_470.bounds().expect("bounds");
        for axis in 0..3 {
            assert!(
                (bounds.min()[axis] - b.min()[axis]).abs() < 1e-4,
                "axis {axis} min {} vs {}",
                bounds.min()[axis],
                b.min()[axis]
            );
            assert!(
                (bounds.max()[axis] - b.max()[axis]).abs() < 1e-4,
                "axis {axis} max {} vs {}",
                bounds.max()[axis],
                b.max()[axis]
            );
        }
    }
}
