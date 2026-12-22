//! Structures on legs (#2338): a water tower and an offshore oil rig.
//!
//! Each kind builds in the box's own orientation. Kind is the only row parameter.

#![expect(
    clippy::indexing_slicing,
    reason = "a point's axis in 0..3, or a fixed ring's corner taken modulo its length"
)]

use core::f32::consts::{FRAC_PI_8, TAU};

use serde::Deserialize;

use crate::parts::post::lerp;
use crate::parts::roof::{Roof, roof};
use crate::parts::wall::Plan;
use crate::prelude::*;
use crate::solid::{cross, facing, strip, unit};

/// The structural tower recipe.
#[derive(Clone, Copy, Debug)]
pub struct Tower;

/// Which tower a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A studio-lot water tower: a cream tank with a conical cap, a round bowl, a railed walkway
    /// and an invented triangle emblem on each side, on four braced legs.
    WaterTank,
    /// An offshore platform: a deck on thick red legs with a tall derrick, a crane, a hut, a
    /// helipad and a flag.
    OilRig,
}

/// What a tower row says.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which tower it is.
    pub kind: Kind,
}

// Per-prop likeness colours, by eye; no role names them.

/// The water tank's cream; the palette's sand hue, lightened.
const CREAM: Colour = Colour::hex(0xf4_ea_cc);
/// The water tower's cap, walkway and legs, a shade below the tank.
const CREAM_SHADE: Colour = Colour::hex(0xe8_dc_b8);
/// The flag pole, leg collars and drill string.
const STEEL: Colour = Colour::hex(0x8a_8a_8a);
/// The rig's grey deck; it snaps blue-grey, and a warmer one snaps to a timber brown.
const DECK: Colour = Colour::hex(0x6e_64_60);
/// The rig's light grey derrick.
const DERRICK: Colour = Colour::hex(0xc8_c8_c8);
/// The hut's pale blue window panes.
const WINDOW: Colour = Colour::hex(0x9a_b4_d2);
/// The hut's tan walls.
const HUT: Colour = Colour::hex(0xaa_82_5f);

/// The shares of the oil rig's box, from its `-x` side and floor, that hold the platform the
/// game draws; the derrick rises above it and the crane's boom reaches past its `+x` side.
const PLATFORM: [f32; 2] = [0.95, 0.7];
/// The deck's underside and top, as shares of the platform's height.
const DECK_Y: [f32; 2] = [0.31, 0.46];

impl Recipe for Tower {
    const NAME: &'static str = "tower";
    /// The smallest real budget (`stunt_gen::budget` never gives less): the main masses fit it.
    const FLOOR: u32 = 120;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let Ok(bounds) = site.box3() else {
            return;
        };
        let mut budget = site.budget();
        match p.kind {
            Kind::WaterTank => water_tank(bounds, &mut budget, m),
            Kind::OilRig => oil_rig(bounds, &mut budget, m),
        }
    }
}

/// Adds `solid` in `colour`, flat-shaded, to `m` when `budget` can pay for it.
fn add(m: &mut Model, budget: &mut Budget, solid: Solid, colour: Colour) {
    let mut child = Model::new();
    child.add(solid, colour, Look::Flat);
    m.try_add(budget, child);
}

/// Adds a closed box over the shares `lo` to `hi` of `b` when `budget` can pay for it.
fn add_box(m: &mut Model, budget: &mut Budget, b: Box3, lo: [f32; 3], hi: [f32; 3], c: Colour) {
    if let Ok(piece) = Box3::try_new(b.point_at(lo), b.point_at(hi)) {
        add(m, budget, Solid::box_(piece), c);
    }
}

/// `p` moved by `k` times `v`.
fn along(p: [f32; 3], v: [f32; 3], k: f32) -> [f32; 3] {
    [0, 1, 2].map(|a| p[a] + v[a] * k)
}

/// The four long sides of a square bar of half-width `half` metres from `a` to `c`: 8 triangles,
/// open at both ends, which its joints hide.
fn bar(a: [f32; 3], c: [f32; 3], half: f32) -> Solid {
    let d = unit(along(c, a, -1.0));
    let up = if d[1].abs() < 0.8 {
        [0.0, 1.0, 0.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let u = unit(cross(d, up));
    let v = cross(d, u);
    let mut out = Solid::default();
    for (n, t) in [(u, v), (v, u)] {
        for sign in [1.0, -1.0] {
            let face = |p: [f32; 3], side: f32| along(along(p, n, sign * half), t, side * half);
            let ring = [face(a, -1.0), face(c, -1.0), face(c, 1.0), face(a, 1.0)];
            out.append(facing(&ring, n.map(|x| x * sign)));
        }
    }
    out
}

/// A flat bar of half-width `half` metres from `a` to `c` facing `normal`, seen from both sides:
/// 4 triangles.
fn ribbon(a: [f32; 3], c: [f32; 3], normal: [f32; 3], half: f32) -> Solid {
    let side = unit(cross(along(c, a, -1.0), normal));
    let edge = |k: f32| [along(a, side, k), along(c, side, k)];
    strip(&edge(half), &edge(-half))
}

/// The side faces between two rings of matching corners about the upright axis through `axis`,
/// open at both ends.
fn skin<const N: usize>(low: [[f32; 3]; N], high: [[f32; 3]; N], axis: [f32; 3]) -> Solid {
    let mut out = Solid::default();
    for k in 0..N {
        let next = (k + 1) % N;
        let ring = [low[k], low[next], high[next], high[k]];
        let mid = [0, 2].map(|a| ring.iter().map(|p| p[a]).sum::<f32>() / 4.0);
        out.append(facing(&ring, [mid[0] - axis[0], 0.0, mid[1] - axis[2]]));
    }
    out
}

/// The level ring of quads between two rings at one height, facing `up` or down.
fn annulus<const N: usize>(inner: [[f32; 3]; N], outer: [[f32; 3]; N], up: bool) -> Solid {
    let mut out = Solid::default();
    let normal = [0.0, if up { 1.0 } else { -1.0 }, 0.0];
    for k in 0..N {
        let next = (k + 1) % N;
        let quad = [inner[k], inner[next], outer[next], outer[k]];
        out.append(facing(&quad, normal));
    }
    out
}

/// The water tower: braced legs, tank, cap, bowl, walkway with a rail, emblems and riser pipe.
fn water_tank(b: Box3, budget: &mut Budget, m: &mut Model) {
    /// The tank's radius, as a share of the box.
    const TANK: f32 = 0.315;
    /// The tank's floor, on the walkway, and its eaves.
    const TANK_Y: [f32; 2] = [0.655, 0.905];
    /// The walkway's outer radius.
    const WALK: f32 = 0.40;
    /// A leg's distance from the axis along `x` and `z`, at its footing and at its head.
    const LEG: [f32; 2] = [0.455, 0.245];
    /// The footing's top, two strut levels and the leg's head.
    const LEVELS: [f32; 4] = [0.04, 0.23, 0.43, 0.65];
    let width = b.width();
    let axis = b.point_at([0.5, 0.0, 0.5]);
    // Twelve sides, a corner on each box axis, so an emblem folds over a corner.
    let ring = |r: f32, y: f32| -> [[f32; 3]; 12] {
        core::array::from_fn(|k| {
            let a = TAU * k as f32 / 12.0;
            b.point_at([0.5 + r * a.cos(), y, 0.5 + r * a.sin()])
        })
    };
    // The four leg centres at height share `y`.
    let legs = |y: f32| -> [[f32; 3]; 4] {
        let t = (y - LEVELS[0]) / (LEVELS[3] - LEVELS[0]);
        let r = LEG[0] + (LEG[1] - LEG[0]) * t;
        [[-r, -r], [r, -r], [r, r], [-r, r]].map(|[x, z]| b.point_at([0.5 + x, y, 0.5 + z]))
    };

    let mut frame = Solid::default();
    for (foot, head) in legs(LEVELS[0]).into_iter().zip(legs(LEVELS[3])) {
        frame.append(bar(foot, head, width * 0.024));
    }
    add(m, budget, frame, CREAM_SHADE);
    let tank = skin(ring(TANK, TANK_Y[0]), ring(TANK, TANK_Y[1]), axis);
    add(m, budget, tank, CREAM);
    let eaves = ring(0.35, TANK_Y[1]);
    let apex = b.point_at([0.5, 0.985, 0.5]);
    let mut cap = Solid::default();
    for (&p, &q) in eaves.iter().zip(eaves.iter().cycle().skip(1)) {
        cap.append(facing(&[p, q, apex], [0.0, 1.0, 0.0]));
    }
    add(m, budget, cap, CREAM_SHADE);
    let bowl_rings = [
        (0.03, 0.51),
        (0.175, 0.535),
        (0.275, 0.585),
        (TANK, TANK_Y[0]),
    ];
    let mut bowl = Solid::default();
    for (&(r, y), &(wide, high)) in bowl_rings.iter().zip(bowl_rings.iter().skip(1)) {
        bowl.append(skin(ring(r, y), ring(wide, high), axis));
    }
    add(m, budget, bowl, CREAM);
    add(
        m,
        budget,
        annulus(ring(TANK, TANK_Y[1]), eaves, false),
        CREAM_SHADE,
    );
    emblems(b, TANK, TANK_Y, budget, m);

    let floor = [TANK_Y[0] - 0.006, TANK_Y[0] + 0.006];
    let mut walkway = annulus(ring(TANK, floor[1]), ring(WALK, floor[1]), true);
    walkway.append(annulus(ring(0.28, floor[0]), ring(WALK, floor[0]), false));
    walkway.append(skin(ring(WALK, floor[0]), ring(WALK, floor[1]), axis));
    add(m, budget, walkway, CREAM_SHADE);

    // Struts at the two middle levels, and a crossed pair of rods in each of the three bays.
    let mut braces = Solid::default();
    for level in [LEVELS[1], LEVELS[2]] {
        let at = legs(level);
        for (&p, &q) in at.iter().zip(at.iter().cycle().skip(1)) {
            braces.append(bar(p, q, width * 0.014));
        }
    }
    let faces = [[0.0, -1.0], [1.0, 0.0], [0.0, 1.0], [-1.0, 0.0]];
    for (&low, &high) in LEVELS.iter().zip(LEVELS.iter().skip(1)) {
        let (low, high) = (legs(low), legs(high));
        for (k, [x, z]) in faces.into_iter().enumerate() {
            let next = (k + 1) % 4;
            for (p, q) in [(low[k], high[next]), (low[next], high[k])] {
                braces.append(ribbon(p, q, [x, 0.0, z], width * 0.007));
            }
        }
    }
    add(m, budget, braces, CREAM_SHADE);
    for [x, z] in [[0.0, 0.0], [0.91, 0.0], [0.91, 0.91], [0.0, 0.91]] {
        add_box(
            m,
            budget,
            b,
            [x, 0.0, z],
            [x + 0.09, LEVELS[0] + 0.005, z + 0.09],
            CREAM_SHADE,
        );
    }
    let riser = bar(
        b.point_at([0.5, 0.0, 0.5]),
        b.point_at([0.5, 0.52, 0.5]),
        width * 0.022,
    );
    add(m, budget, riser, CREAM_SHADE);

    let rail_y = [floor[1], floor[1] + 0.05];
    let mut rail = Solid::default();
    let (feet, tops) = (ring(WALK, rail_y[0]), ring(WALK, rail_y[1]));
    for k in 0..12 {
        let out = [feet[k][0] - axis[0], 0.0, feet[k][2] - axis[2]];
        rail.append(ribbon(feet[k], tops[k], out, width * 0.005));
        let next = (k + 1) % 12;
        rail.append(ribbon(tops[k], tops[next], out, width * 0.006));
    }
    add(m, budget, rail, CREAM_SHADE);
    // The finial closes the cap's point.
    let knob = |y: f32, r: f32| -> [[f32; 3]; 4] {
        [[r, 0.0], [0.0, r], [-r, 0.0], [0.0, -r]].map(|[x, z]| b.point_at([0.5 + x, y, 0.5 + z]))
    };
    let mut finial = skin(knob(0.965, 0.012), knob(1.0, 0.012), axis);
    finial.append(facing(&knob(1.0, 0.012), [0.0, 1.0, 0.0]));
    add(m, budget, finial, CREAM_SHADE);
}

/// The tank's emblem, our own invention: a triangle, half red and half blue, on each of the four
/// sides that face between the legs, folded over the tank's corner there.
fn emblems(b: Box3, tank: f32, tank_y: [f32; 2], budget: &mut Budget, m: &mut Model) {
    /// The emblem's foot and peak, as shares of the tank's height.
    const Y: [f32; 2] = [0.27, 0.88];
    /// How much of a tank side each half covers.
    const REACH: f32 = 0.96;
    /// How far out the emblem stands, as a share of the tank's radius.
    const PROUD: f32 = 1.012;
    let point = |p: [f32; 2], y: f32| {
        let y = tank_y[0] + (tank_y[1] - tank_y[0]) * y;
        b.point_at([0.5 + p[0], y, 0.5 + p[1]])
    };
    for (side, colour) in [(-1.0, swatch::DARK_BLUE), (1.0, swatch::RED)] {
        let mut halves = Solid::default();
        for quarter in 0..4 {
            let corner = |k: f32| {
                let a = TAU * (quarter as f32 / 4.0 + k / 12.0);
                [tank * PROUD * a.cos(), tank * PROUD * a.sin()]
            };
            let (fold, far) = (corner(0.0), corner(side));
            let end = [0, 1].map(|a| fold[a] + (far[a] - fold[a]) * REACH);
            let half = [point(fold, Y[0]), point(end, Y[0]), point(fold, Y[1])];
            halves.append(facing(&half, [fold[0] + far[0], 0.0, fold[1] + far[1]]));
        }
        add(m, budget, halves, colour);
    }
}

/// The oil rig: the platform on its legs, the derrick, the crane, the hut, the helipad and the
/// flag.
///
/// Everything a film meets on the deck keeps its place on the platform ([`PLATFORM`]); only the
/// derrick rises above it and only the crane reaches past it.
fn oil_rig(b: Box3, budget: &mut Budget, m: &mut Model) {
    let top = b.point_at([PLATFORM[0], PLATFORM[1], 1.0]);
    let Ok(p) = Box3::try_new(b.min(), top) else {
        return;
    };
    rig_deck(p, budget, m);
    derrick(p, budget, m);
    rig_legs(p, budget, m);
    helipad(p, DECK_Y[1], budget, m);
    hut(p, DECK_Y[1], budget, m);
    let width = p.width();
    let pole = bar(
        p.point_at([0.13, DECK_Y[1], 0.96]),
        p.point_at([0.13, DECK_Y[1] + 0.075, 0.96]),
        width * 0.0012,
    );
    add(m, budget, pole, STEEL);
    // A two-sided triangular pennant, pointing inward.
    let pennant = [
        p.point_at([0.13, DECK_Y[1] + 0.075, 0.96]),
        p.point_at([0.13, DECK_Y[1] + 0.035, 0.96]),
        p.point_at([0.13, DECK_Y[1] + 0.055, 0.90]),
    ];
    let mut flag = facing(&pennant, [1.0, 0.0, 0.0]);
    flag.append(facing(&pennant, [-1.0, 0.0, 0.0]));
    add(m, budget, flag, swatch::DARK_RED);
    crane(p, budget, m);
}

/// The deck slab, its upper edge a yellow band.
fn rig_deck(p: Box3, budget: &mut Budget, m: &mut Model) {
    const BAND: f32 = 0.425;
    let ring = |y: f32| {
        [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]].map(|[x, z]| p.point_at([x, y, z]))
    };
    let axis = p.center();
    let mut slab = skin(ring(DECK_Y[0]), ring(BAND), axis);
    slab.append(facing(&ring(DECK_Y[0]), [0.0, -1.0, 0.0]));
    slab.append(facing(&ring(DECK_Y[1]), [0.0, 1.0, 0.0]));
    add(m, budget, slab, DECK);
    let band = skin(ring(BAND), ring(DECK_Y[1]), axis);
    add(m, budget, band, swatch::YELLOW);
}

/// Six thick red legs with grey collars, and diagonal braces between them on all four sides.
fn rig_legs(p: Box3, budget: &mut Budget, m: &mut Model) {
    const X: [f32; 3] = [0.04, 0.5, 0.96];
    const Z: [f32; 2] = [0.06, 0.94];
    /// Where a leg's red gives way to its collar.
    const COLLAR: f32 = 0.235;
    let width = p.width();
    let leg = |x: f32, z: f32, y: [f32; 2], r: f32| {
        let ring = |y: f32| -> [[f32; 3]; 6] {
            let c = p.point_at([x, y, z]);
            core::array::from_fn(|k| {
                let a = TAU * k as f32 / 6.0;
                [c[0] + r * a.cos(), c[1], c[2] + r * a.sin()]
            })
        };
        skin(ring(y[0]), ring(y[1]), p.point_at([x, 0.0, z]))
    };
    let (mut red, mut collars) = (Solid::default(), Solid::default());
    for x in X {
        for z in Z {
            red.append(leg(x, z, [0.0, COLLAR], width * 0.017));
            collars.append(leg(x, z, [COLLAR, DECK_Y[0]], width * 0.021));
        }
    }
    add(m, budget, red, swatch::RED);
    add(m, budget, collars, STEEL);
    let mut braces = Solid::default();
    let mut brace = |from: [f32; 2], to: [f32; 2]| {
        let low = p.point_at([from[0], 0.03, from[1]]);
        let high = p.point_at([to[0], 0.29, to[1]]);
        braces.append(bar(low, high, width * 0.005));
    };
    for z in Z {
        // Each long side: up from the outer legs to the middle one.
        brace([X[0], z], [X[1], z]);
        brace([X[2], z], [X[1], z]);
    }
    for x in [X[0], X[2]] {
        brace([x, Z[0]], [x, Z[1]]);
        brace([x, Z[1]], [x, Z[0]]);
    }
    add(m, budget, braces, STEEL);
}

/// The derrick: a tall lattice narrowing upward, crossed in every bay, with a yellow band, a red
/// one near the top and a crown block, over a drill string that runs down to the sea.
fn derrick(p: Box3, budget: &mut Budget, m: &mut Model) {
    /// The foot's middle and half size on the platform. The foot grows toward `+x` and `+z`: a film
    /// puts a camera on the open deck at its `-x`, `-z` corner.
    const CENTRE: [f32; 2] = [0.72, 0.535];
    const HALF: [f32; 2] = [0.11, 0.155];
    /// The top's size as a share of the foot's.
    const TAPER: f32 = 0.24;
    /// The heights of the lattice's levels, as shares of the derrick's; the bays shorten upward.
    const LEVELS: [f32; 5] = [0.0, 0.32, 0.59, 0.81, 0.98];
    const STEP: f32 = 0.022;
    let width = p.width();
    let axis = p.point_at([CENTRE[0], 0.0, CENTRE[1]]);
    let top = 1.0 / PLATFORM[1];
    // The four corners at share `t` of the height, `grow` times as far out as the legs.
    let ring = |t: f32, grow: f32| {
        let s = (1.0 - (1.0 - TAPER) * t) * grow;
        let y = DECK_Y[1] + (top - DECK_Y[1]) * t;
        [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]]
            .map(|[x, z]| p.point_at([CENTRE[0] + x * HALF[0] * s, y, CENTRE[1] + z * HALF[1] * s]))
    };
    // A closed square collar around the lattice from `t[0]` to `t[1]`.
    let collar = |t: [f32; 2], grow: f32| {
        let (low, high) = (ring(t[0], grow), ring(t[1], grow));
        let mut out = skin(low, high, axis);
        out.append(facing(&low, [0.0, -1.0, 0.0]));
        out.append(facing(&high, [0.0, 1.0, 0.0]));
        out
    };
    let mut lattice = Solid::default();
    for (foot, head) in ring(0.0, 1.0).into_iter().zip(ring(LEVELS[4], 1.0)) {
        lattice.append(bar(foot, head, width * 0.0055));
    }
    let faces = [[0.0, -1.0], [1.0, 0.0], [0.0, 1.0], [-1.0, 0.0]];
    for (bay, (&low, &high)) in LEVELS.iter().zip(LEVELS.iter().skip(1)).enumerate() {
        let (low, high) = (ring(low, 1.0), ring(high, 1.0));
        for (k, [x, z]) in faces.into_iter().enumerate() {
            let next = (k + 1) % 4;
            // The foot of the `-x` face is open, the door pipe is hauled in by; a film's camera
            // looks out through it.
            let door = bay == 0 && x < 0.0;
            let web = [
                (high[k], high[next]),
                (low[k], high[next]),
                (low[next], high[k]),
            ];
            for (a, c) in web.into_iter().take(if door { 1 } else { 3 }) {
                lattice.append(ribbon(a, c, [x, 0.0, z], width * 0.0036));
            }
        }
    }
    add(m, budget, lattice, DERRICK);
    let yellow = collar([LEVELS[2] - STEP, LEVELS[2] + 2.0 * STEP], 1.12);
    add(m, budget, yellow, swatch::YELLOW);
    let red = collar([LEVELS[3] + 2.0 * STEP, LEVELS[3] + 4.0 * STEP], 1.27);
    add(m, budget, red, swatch::RED);
    add(m, budget, collar([LEVELS[4] - STEP, 1.0], 1.3), DERRICK);
    let string = bar(
        p.point_at([CENTRE[0], 0.0, CENTRE[1]]),
        p.point_at([CENTRE[0], 1.0, CENTRE[1]]),
        width * 0.008,
    );
    add(m, budget, string, STEEL);
}

/// The crane at the `+x`, `+z` corner, across the deck from the helipad: a cab on a pedestal, and a
/// yellow lattice boom leaning out over the sea with a hook on its cable.
fn crane(p: Box3, budget: &mut Budget, m: &mut Model) {
    /// The pedestal's middle on the platform.
    const AT: [f32; 2] = [0.875, 0.86];
    /// The cab's floor and roof.
    const CAB_Y: [f32; 2] = [0.56, 0.67];
    let width = p.width();
    let reach = 1.0 / PLATFORM[0];
    let at = |x: f32, y: f32, dz: f32| {
        let q = p.point_at([x, y, AT[1]]);
        [q[0], q[1], q[2] + dz * width]
    };
    let pedestal = bar(
        at(AT[0], DECK_Y[1], 0.0),
        at(AT[0], CAB_Y[0], 0.0),
        width * 0.02,
    );
    add(m, budget, pedestal, STEEL);
    add_box(
        m,
        budget,
        p,
        [AT[0] - 0.045, CAB_Y[0], AT[1] - 0.05],
        [AT[0] + 0.035, CAB_Y[1], AT[1] + 0.05],
        swatch::YELLOW,
    );
    // The boom: two chords a side, wide at the foot and closing on the tip, braced in a zigzag.
    let tip = at(reach - 0.012, 1.13, 0.0);
    let mut boom = Solid::default();
    for side in [-1.0, 1.0] {
        let end = along(tip, [0.0, 0.0, side], width * 0.006);
        let under = at(AT[0] + 0.045, CAB_Y[0] + 0.03, side * 0.021);
        let over = at(AT[0] + 0.015, CAB_Y[1], side * 0.021);
        boom.append(bar(under, end, width * 0.0045));
        boom.append(bar(over, end, width * 0.0045));
        for k in 0..5 {
            let (s, t) = (k as f32 / 6.0, (k + 1) as f32 / 6.0);
            let (a, c) = if k % 2 == 0 {
                (over, under)
            } else {
                (under, over)
            };
            let web = ribbon(
                lerp(a, end, s),
                lerp(c, end, t),
                [0.0, 0.0, 1.0],
                width * 0.0032,
            );
            boom.append(web);
        }
    }
    let mast = at(AT[0] - 0.05, 0.86, 0.0);
    boom.append(bar(at(AT[0] - 0.02, CAB_Y[1], 0.0), mast, width * 0.005));
    add(m, budget, boom, swatch::YELLOW);
    let hook = [0.735, 0.775];
    let mut lines = bar(mast, tip, width * 0.0016);
    lines.append(bar(at(reach - 0.012, hook[1], 0.0), tip, width * 0.0016));
    add(m, budget, lines, swatch::BLACK);
    for (y, half) in [([1.115, 1.145], 0.012), (hook, 0.009)] {
        let middle = reach - 0.012;
        let depth = half * width / p.length();
        add_box(
            m,
            budget,
            p,
            [middle - half, y[0], AT[1] - depth],
            [middle + half, y[1], AT[1] + depth],
            swatch::RED,
        );
    }
}

/// The helipad toward `-x`, long in `z`: a red pad, with a white ring and `H` at its `+z` end.
fn helipad(b: Box3, deck: f32, budget: &mut Budget, m: &mut Model) {
    const CENTRE: [f32; 2] = [0.13, 0.74];
    add_box(
        m,
        budget,
        b,
        [0.06, deck, 0.50],
        [0.20, deck + 0.004, 0.88],
        swatch::DARK_RED,
    );
    let width = b.width();
    let radius = 0.062 * width;
    let top = b.point_at([CENTRE[0], deck + 0.006, CENTRE[1]]);
    let at = |dx: f32, dz: f32| [top[0] + dx * radius, top[1], top[2] + dz * radius];
    let corners: [[f32; 3]; 8] = core::array::from_fn(|k| {
        let a = FRAC_PI_8 + TAU * k as f32 / 8.0;
        at(a.cos(), a.sin())
    });
    let ring = corners.iter().zip(corners.iter().cycle().skip(1));
    // The two legs of the `H` run along `x`, its bar along `z`.
    let letter = [
        (at(-0.5, -0.35), at(0.5, -0.35)),
        (at(-0.5, 0.35), at(0.5, 0.35)),
        (at(0.0, -0.35), at(0.0, 0.35)),
    ];
    let mut marking = Solid::default();
    for (from, to) in ring.map(|(&from, &to)| (from, to)).chain(letter) {
        marking.append(stripe(from, to, width * 0.0012));
    }
    add(m, budget, marking, swatch::WHITE);
}

/// A level stripe of half-width `half` metres from `from` to `to`, facing up.
fn stripe(from: [f32; 3], to: [f32; 3], half: f32) -> Solid {
    let (dx, dz) = (to[0] - from[0], to[2] - from[2]);
    let scale = half / dx.hypot(dz).max(f32::EPSILON);
    let (sx, sz) = (-dz * scale, dx * scale);
    let side = |p: [f32; 3], sign: f32| [p[0] + sign * sx, p[1], p[2] + sign * sz];
    let ring = [
        side(from, -1.0),
        side(to, -1.0),
        side(to, 1.0),
        side(from, 1.0),
    ];
    facing(&ring, [0.0, 1.0, 0.0])
}

/// The hut: tan walls under a gable, with a door and a window to `+z` and two windows on each
/// long side.
fn hut(b: Box3, deck: f32, budget: &mut Budget, m: &mut Model) {
    const X: [f32; 2] = [0.25, 0.37];
    const Z: [f32; 2] = [0.03, 0.24];
    const EAVES: f32 = 0.57;
    /// How far a window stands off its wall, as a share.
    const PROUD: f32 = 0.0015;
    let (lo, hi) = ([X[0], deck, Z[0]], [X[1], EAVES, Z[1]]);
    add_box(m, budget, b, lo, hi, HUT);
    if let Ok(top) = Box3::try_new(
        b.point_at([X[0] - 0.01, EAVES, Z[0] - 0.01]),
        b.point_at([X[1] + 0.01, 0.66, Z[1] + 0.01]),
    ) {
        let gable = roof(
            top,
            Roof::Gable,
            Plan::Rect,
            false,
            Side::S,
            swatch::ROOF_WOOD,
            HUT,
            8,
        );
        m.try_add(budget, gable.model);
    }
    let front = Z[1] + PROUD;
    let on_front = |x: [f32; 2], y: [f32; 2]| {
        let ring = [[x[0], y[0]], [x[1], y[0]], [x[1], y[1]], [x[0], y[1]]];
        facing(
            &ring.map(|[x, y]| b.point_at([x, y, front])),
            [0.0, 0.0, 1.0],
        )
    };
    let door = on_front([0.27, 0.295], [deck, 0.535]);
    add(m, budget, door, swatch::DARK_WOOD);
    let mut windows = on_front([0.315, 0.35], [0.505, 0.54]);
    for (x, out) in [(X[0] - PROUD, -1.0), (X[1] + PROUD, 1.0)] {
        for z in [0.07, 0.155] {
            let ring = [[0.505, z], [0.505, z + 0.045], [0.54, z + 0.045], [0.54, z]];
            let ring = ring.map(|[y, z]| b.point_at([x, y, z]));
            windows.append(facing(&ring, [out, 0.0, 0.0]));
        }
    }
    add(m, budget, windows, WINDOW);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{CheckOpts, check_recipe, recipe_case};

    fn site(size: [f32; 3]) -> Site {
        Site {
            size,
            seed: 0,
            budget: 790,
        }
    }

    fn corners(kind: Kind, size: [f32; 3], colour: Colour) -> Vec<[f32; 3]> {
        let mut m = Model::new();
        Tower::build(&Params { kind }, &site(size), &mut m);
        let mesh = m.finish_with(size, Tower::FIT);
        mesh.triangles
            .iter()
            .zip(&mesh.corner_colours)
            .flat_map(|((tri, _), rgb)| tri.iter().copied().zip(rgb.iter().copied()))
            .filter(|(_, c)| *c == colour.0)
            .map(|(p, _)| p)
            .collect()
    }

    #[test]
    fn towers_fill_their_box_within_their_budget() {
        let cases = [
            recipe_case("water-tank", r#"{ kind = "water_tank" }"#),
            recipe_case("oil-rig", r#"{ kind = "oil_rig" }"#),
        ];
        check_recipe::<Tower>(
            &cases,
            &[(58, 0), (79, 0), (79, 4)],
            CheckOpts {
                fit: Tower::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn no_piece_is_dropped_at_a_rows_budget() {
        for (kind, size, tris, near) in [
            (Kind::OilRig, RIG, 79, 4),
            (Kind::OilRig, RIG, 79, 0),
            (Kind::WaterTank, TANK, 58, 0),
        ] {
            let count = |budget| {
                let mut m = Model::new();
                Tower::build(
                    &Params { kind },
                    &Site {
                        size,
                        seed: 0,
                        budget,
                    },
                    &mut m,
                );
                m.tris()
            };
            let row = budget(tris, near);
            assert_eq!(count(row), count(100_000), "{kind:?} is over its {row}");
        }
    }

    /// The rows' own box: the game's platform and the room the derrick and the crane take.
    const RIG: [f32; 3] = [35.35, 27.0, 23.64];
    /// The rows' own tank box.
    const TANK: [f32; 3] = [2.44, 5.38, 2.44];

    /// The least and greatest corner of `points`, which must not be empty.
    fn span(points: &[[f32; 3]]) -> [[f32; 3]; 2] {
        assert!(!points.is_empty(), "nothing in that colour");
        let edge = |pick: fn(f32, f32) -> f32| {
            [0, 1, 2].map(|a| points.iter().map(|p| p[a]).reduce(pick).unwrap_or(0.0))
        };
        [edge(f32::min), edge(f32::max)]
    }

    fn near(got: f32, want: f32, what: &str) {
        assert!((got - want).abs() < 0.05, "{what}: {got}, not {want}");
    }

    /// The deck, pad and hut stand where they stood before the box grew for the derrick and the
    /// crane: films land on, park on and film from them.
    #[test]
    fn the_platform_keeps_its_size_in_metres() {
        let left = -RIG[0] / 2.0;
        let [lo, hi] = span(&corners(Kind::OilRig, RIG, DECK));
        near(lo[0], left, "the deck's -x side");
        near(hi[0], left + 33.58, "the deck's +x side");
        near(hi[2] - lo[2], 23.64, "the deck's length");
        near(hi[1], 0.46 * 18.9, "the deck's top");
        let [lo, hi] = span(&corners(Kind::OilRig, RIG, swatch::WHITE));
        near(
            f32::midpoint(lo[0], hi[0]),
            left + 0.13 * 33.58,
            "the pad's middle, x",
        );
        near(
            f32::midpoint(lo[2], hi[2]),
            0.24 * 23.64,
            "the pad's middle, z",
        );
        let [lo, hi] = span(&corners(Kind::OilRig, RIG, HUT));
        near(lo[0], left + 0.24 * 33.58, "the hut's -x side");
        near(hi[2], -0.25 * 23.64, "the hut's +z side");
    }

    #[test]
    fn the_derrick_towers_over_the_platform() {
        let [lo, hi] = span(&corners(Kind::OilRig, RIG, DERRICK));
        near(hi[1], RIG[1], "the derrick's top");
        assert!((lo[1] - 0.46 * 18.9).abs() < 0.2, "the derrick floats");
        assert!(hi[1] - lo[1] > 18.0, "the derrick is short");
        let at = |y: f32| {
            let slice = corners(Kind::OilRig, RIG, DERRICK);
            let slice: Vec<_> = slice
                .into_iter()
                .filter(|p| (p[1] - y).abs() < 0.8)
                .collect();
            let [lo, hi] = span(&slice);
            hi[0] - lo[0]
        };
        assert!(at(lo[1]) > 2.5 * at(hi[1]), "the derrick does not narrow");
    }

    /// Nothing but the pad, its marking and the flag stands over the pad, at any height.
    #[test]
    fn nothing_overhangs_the_helipad() {
        let left = -RIG[0] / 2.0;
        let pad = |p: &[f32; 3]| p[0] < left + 0.21 * 33.58 && p[2] > 0.0 && p[1] > 0.47 * 18.9;
        for colour in [DERRICK, swatch::YELLOW, swatch::RED, swatch::BLACK, HUT] {
            let over = corners(Kind::OilRig, RIG, colour);
            assert!(!over.iter().any(pad), "{colour:?} is over the helipad");
        }
    }

    /// The crane leans out past the deck's `+x` side, its hook on a cable under the tip.
    #[test]
    fn the_crane_hangs_its_hook_past_the_deck() {
        let deck = -RIG[0] / 2.0 + 33.58;
        let line = corners(Kind::OilRig, RIG, swatch::BLACK);
        let cable: Vec<_> = line.iter().filter(|p| p[0] > deck + 0.9).copied().collect();
        let [low, high] = span(&cable);
        assert!(high[1] - low[1] > 5.0, "no hanging cable");
        let hook = corners(Kind::OilRig, RIG, swatch::RED);
        let hook: Vec<_> = hook.into_iter().filter(|p| p[0] > deck + 0.9).collect();
        assert!(
            hook.iter().any(|p| (p[1] - low[1]).abs() < 1.0),
            "no hook at the cable's end"
        );
        let boom = corners(Kind::OilRig, RIG, swatch::YELLOW);
        assert!(
            boom.iter().any(|p| p[0] > deck + 0.9),
            "no boom past the deck"
        );
    }

    #[test]
    fn the_legs_are_thick_and_red() {
        let red = corners(Kind::OilRig, RIG, swatch::RED);
        let corner: Vec<_> = red
            .into_iter()
            .filter(|p| p[1] < 8.0 && p[0] < -14.0 && p[2] < 0.0)
            .collect();
        let [lo, hi] = span(&corner);
        assert!(hi[0] - lo[0] > 1.0, "a leg {} wide", hi[0] - lo[0]);
        near(lo[1], 0.0, "a leg's foot");
    }

    /// The bay a film's camera looks out through, at the foot of the derrick's `-x` face, has no
    /// brace across it.
    #[test]
    fn the_derricks_door_is_open() {
        let derrick = corners(Kind::OilRig, RIG, DERRICK);
        let left = -RIG[0] / 2.0;
        let middle = (0.535 - 0.5) * 23.64;
        let across = derrick.as_chunks::<3>().0.iter().filter(|t| {
            let c = [0, 1, 2].map(|a| t.iter().map(|p| p[a]).sum::<f32>() / 3.0);
            c[0] < left + 0.66 * 33.58 && (9.5..13.5).contains(&c[1]) && (c[2] - middle).abs() < 2.4
        });
        assert_eq!(across.count(), 0, "a brace crosses the door");
    }

    /// The emblem shows on all four sides, on the tank and nowhere else.
    #[test]
    fn an_emblem_faces_each_side_of_the_tank() {
        let tank = span(&corners(Kind::WaterTank, TANK, CREAM));
        for colour in [swatch::RED, swatch::DARK_BLUE] {
            let emblem = corners(Kind::WaterTank, TANK, colour);
            for (axis, sign) in [(0, 1.0), (0, -1.0), (2, 1.0), (2, -1.0)] {
                let side = emblem.iter().filter(|p| p[axis] * sign > 0.7).count();
                assert!(side > 0, "{colour:?} is missing on axis {axis} {sign}");
            }
            let [lo, hi] = span(&emblem);
            assert!(lo[1] > 3.5 && hi[1] < tank[1][1], "off the tank");
        }
    }

    #[test]
    fn the_tank_has_a_bowl_and_a_wider_walkway() {
        let tank = corners(Kind::WaterTank, TANK, CREAM);
        let [lo, hi] = span(&tank);
        let wall = 0.655 * TANK[1];
        assert!(lo[1] < wall - 0.6, "no bowl under the tank");
        let trim = corners(Kind::WaterTank, TANK, CREAM_SHADE);
        let walk: Vec<_> = trim
            .into_iter()
            .filter(|p| (p[1] - wall).abs() < 0.05)
            .collect();
        let walk = span(&walk);
        assert!(
            walk[1][0] > hi[0] + 0.15,
            "the walkway is no wider than the tank"
        );
    }

    #[test]
    fn the_flag_flies_over_the_deck() {
        let red = corners(Kind::OilRig, [30.0, 18.0, 20.0], swatch::DARK_RED);
        let top = red.iter().map(|p| p[1]).fold(0.0, f32::max);
        assert!(
            top > 0.5 * 18.0 * PLATFORM[1],
            "no flag above the helipad: {top}"
        );
    }

    #[test]
    fn the_tank_stands_on_its_legs() {
        let tank = corners(Kind::WaterTank, TANK, CREAM);
        assert!(!tank.is_empty());
        assert!(
            tank.iter().all(|p| p[1] > 2.5),
            "the tank reaches the ground"
        );
    }

    #[test]
    fn the_helipad_is_clear_of_the_hut() {
        let size = [30.0, 18.0, 20.0];
        let hut = corners(Kind::OilRig, size, HUT);
        let pad = corners(Kind::OilRig, size, swatch::DARK_RED);
        assert!(!hut.is_empty() && !pad.is_empty());
        assert!(hut.iter().all(|p| p[2] < 0.0), "the hut is not toward -z");
        assert!(pad.iter().all(|p| p[2] >= 0.0), "the pad is not toward +z");
        assert!(pad.iter().all(|p| p[0] < 0.0), "the pad is not toward -x");
    }

    #[test]
    fn the_derrick_is_toward_plus_x() {
        let derrick = corners(Kind::OilRig, [30.0, 18.0, 20.0], DERRICK);
        assert!(!derrick.is_empty());
        assert!(
            derrick.iter().all(|p| p[0] > 0.0),
            "the derrick is not at +x"
        );
    }
}
