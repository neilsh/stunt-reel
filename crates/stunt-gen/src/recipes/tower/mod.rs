//! Towers and masts (#2338, #3464): a water tower, an offshore oil rig, a radio mast, a lookout
//! tower, control towers, a watch tower, a tower crane and a round storage tank.
//!
//! Each kind builds in the box's own orientation. A row names its kind, and a control tower what it
//! stands among.

#![expect(
    clippy::indexing_slicing,
    reason = "a point's axis in 0..3, or a fixed ring's corner taken modulo its length"
)]

use core::f32::consts::{FRAC_1_SQRT_2, FRAC_PI_8, TAU};

use serde::Deserialize;

use crate::parts::mark::on_points;
use crate::parts::post::lerp;
use crate::parts::roof::{Roof, roof};
use crate::parts::wall::Plan;
use crate::prelude::*;
use crate::solid::{cross, facing, strip, unit};
use crate::space::DetailTier;

mod control;
mod lookout;
mod radio_mast;
mod storage_tank;
mod tower_crane;
mod watch;

/// The structural tower recipe.
#[derive(Clone, Copy, Debug)]
pub struct Tower;

/// Which tower a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A studio-lot water tower: a cream tank with a conical cap, a round bowl, a railed walkway
    /// and a plain blue triangle on each side, on four braced legs.
    WaterTank,
    /// An offshore platform: a deck on thick red legs with a stout derrick, a small crane, a hut,
    /// a helipad and a flag. A far version's low budget draws the same masses without the finer
    /// pieces.
    OilRig,
    /// A tapering red-and-white lattice mast with two dishes and a beacon on its tip.
    RadioMast,
    /// An open lookout tower: braced legs, a railed deck with a ladder and a pyramid roof.
    Lookout,
    /// An airfield control tower with a night-lit cab and a beacon.
    Control,
    /// A slim watch tower: a shaft under a night-lit lookout cab with a pointed roof and a beacon.
    Watch,
    /// A tower crane: a lattice mast, a jib along `z`, a counterweight and a pennant.
    TowerCrane,
    /// A low round storage tank.
    StorageTank,
}

/// The buildings a control tower stands among.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Feature {
    /// Low wings spread round the tower.
    Wings,
    /// A tower at the `-x` end of a long low block along `x`.
    Annex,
    /// A tower at the `+x` end of a hangar hall with an office wing.
    Terminal,
}

/// What a tower row says.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which tower it is.
    pub kind: Kind,
    /// What a control tower stands among.
    #[serde(default)]
    pub features: Vec<Feature>,
}

// Per-prop likeness colours, by eye; no role names them.

/// The water tank's cream; the palette's sand hue, lightened.
const CREAM: Colour = Colour::hex(0xf4_ea_cc);
/// The water tower's cap, walkway and legs, a shade below the tank.
const CREAM_SHADE: Colour = Colour::hex(0xe8_dc_b8);
/// The flag pole, leg collars and drill string.
const STEEL: Colour = Colour::hex(0x8a_8a_8a);
/// The rig's blue-grey deck; a warmer grey snaps to a timber brown.
const DECK: Colour = Colour::hex(0x5e_66_74);
/// The rig's light grey derrick.
const DERRICK: Colour = Colour::hex(0xc8_c8_c8);
/// The hut's pale blue window panes.
const WINDOW: Colour = Colour::hex(0x9a_b4_d2);
/// The helipad's green: of the greens tried, the one that stays green furthest into the dark.
const PAD: Colour = swatch::GRASS;
/// The helipad's rim, a shade below its white `H`.
const PAD_RIM: Colour = Colour::hex(0xd4_d4_d4);
/// The hut's tan walls.
const HUT: Colour = swatch::WOOD;

/// The shares of the oil rig's box, in `y` from its floor and in `z` from its `+z` side, that hold
/// the platform the game draws; the derrick rises above it and the crane's boom reaches past its
/// `-z` side.
const PLATFORM: [f32; 2] = [18.9 / 19.5, 23.64 / 24.7];
/// The deck's underside and top, as shares of the platform's height.
const DECK_Y: [f32; 2] = [0.31, 0.46];

impl Recipe for Tower {
    const NAME: &'static str = "tower";
    const FIT: FitMode = FitMode::Exact;
    /// The smallest real budget (`stunt_gen::budget` never gives less): the main masses fit it.
    const FLOOR: u32 = 120;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let Ok(bounds) = site.box3() else {
            return;
        };
        let mut budget = site.budget();
        let far = site.detail().tier == DetailTier::Low;
        match p.kind {
            Kind::WaterTank => water_tank(bounds, &mut budget, m),
            Kind::OilRig => oil_rig(bounds, far, &mut budget, m),
            Kind::RadioMast => radio_mast::build(bounds, &mut budget, m),
            Kind::Lookout => lookout::build(bounds, &mut budget, m),
            Kind::Control => control::build(bounds, &p.features, &mut budget, m),
            Kind::Watch => watch::build(bounds, &mut budget, m),
            Kind::TowerCrane => tower_crane::build(bounds, &mut budget, m),
            Kind::StorageTank => storage_tank::build(bounds, &mut budget, m),
        }
    }

    fn check(p: &Params) -> Result<(), RecipeError> {
        if !p.features.is_empty() && p.kind != Kind::Control {
            return Err(RecipeError::invalid(
                "only a control tower stands among buildings",
            ));
        }
        if p.features.len() > 1 {
            return Err(RecipeError::invalid(
                "a control tower stands among one kind of building",
            ));
        }
        Ok(())
    }
}

/// Adds `solid` in `colour`, flat-shaded, to `m` when `budget` can pay for it, and says
/// whether it did.
fn add(m: &mut Model, budget: &mut Budget, solid: Solid, colour: Colour) -> bool {
    m.try_add_solid(budget, solid, colour, Look::Flat)
}

/// Adds a closed box over the shares `lo` to `hi` of `b` when `budget` can pay for it, and says
/// whether it did.
fn add_box(
    m: &mut Model,
    budget: &mut Budget,
    b: Box3,
    lo: [f32; 3],
    hi: [f32; 3],
    c: Colour,
) -> bool {
    m.try_add_box(budget, b.point_at(lo), b.point_at(hi), c)
}

/// `p` moved by `k` times `v`.
fn along(p: [f32; 3], v: [f32; 3], k: f32) -> [f32; 3] {
    [0, 1, 2].map(|a| p[a] + v[a] * k)
}

/// Paints the convex ring through `points` on the faces within `reach` metres facing `out`.
fn paint(
    m: &mut Model,
    budget: &mut Budget,
    points: &[[f32; 3]],
    out: [f32; 3],
    reach: f32,
    c: Colour,
) {
    on_points(points, out, reach, c).lay(m, budget);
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
    /// A leg's foot, on its footing, and its head.
    const LEG_Y: [f32; 2] = [0.04, 0.65];
    /// The two brace levels; the bay above them, beside the bowl, is open.
    const BRACE_Y: [f32; 2] = [0.29, 0.52];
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
        let t = (y - LEG_Y[0]) / (LEG_Y[1] - LEG_Y[0]);
        let r = LEG[0] + (LEG[1] - LEG[0]) * t;
        [[-r, -r], [r, -r], [r, r], [-r, r]].map(|[x, z]| b.point_at([0.5 + x, y, 0.5 + z]))
    };

    let mut frame = Solid::default();
    for (foot, head) in legs(LEG_Y[0]).into_iter().zip(legs(LEG_Y[1])) {
        frame.append(bar(foot, head, width * 0.024));
    }
    add(m, budget, frame, CREAM_SHADE);
    let tank = skin(ring(TANK, TANK_Y[0]), ring(TANK, TANK_Y[1]), axis);
    let has_tank = add(m, budget, tank, CREAM);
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
    if has_tank {
        emblems(b, TANK, TANK_Y, budget, m);
    }

    let floor = [TANK_Y[0] - 0.006, TANK_Y[0] + 0.006];
    let mut walkway = annulus(ring(TANK, floor[1]), ring(WALK, floor[1]), true);
    walkway.append(annulus(ring(0.28, floor[0]), ring(WALK, floor[0]), false));
    walkway.append(skin(ring(WALK, floor[0]), ring(WALK, floor[1]), axis));
    add(m, budget, walkway, CREAM_SHADE);

    // At each brace level a light strut on every side, and a crossed pair of thin rods below it.
    let mut braces = Solid::default();
    let faces = [[0.0, -1.0], [1.0, 0.0], [0.0, 1.0], [-1.0, 0.0]];
    for (low, high) in [(LEG_Y[0], BRACE_Y[0]), (BRACE_Y[0], BRACE_Y[1])] {
        let (low, high) = (legs(low), legs(high));
        for (k, [x, z]) in faces.into_iter().enumerate() {
            let next = (k + 1) % 4;
            braces.append(bar(high[k], high[next], width * 0.008));
            for (p, q) in [(low[k], high[next]), (low[next], high[k])] {
                braces.append(ribbon(p, q, [x, 0.0, z], width * 0.004));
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
            [x + 0.09, LEG_Y[0] + 0.005, z + 0.09],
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

/// The tank's emblem, our own invention: a plain blue triangle on each of the four sides that face
/// between the legs, folded over the tank's corner there.
fn emblems(b: Box3, tank: f32, tank_y: [f32; 2], budget: &mut Budget, m: &mut Model) {
    /// The emblem's foot and peak, as shares of the tank's height.
    const Y: [f32; 2] = [0.27, 0.88];
    /// How much of a tank side each half covers.
    const REACH: f32 = 0.96;
    let point = |p: [f32; 2], y: f32| {
        let y = tank_y[0] + (tank_y[1] - tank_y[0]) * y;
        b.point_at([0.5 + p[0], y, 0.5 + p[1]])
    };
    // The outline lies on the tank's own faces.
    let reach = 1e-3 * b.width().max(b.length());
    for side in [-1.0, 1.0] {
        for quarter in 0..4 {
            let corner = |k: f32| {
                let a = TAU * (quarter as f32 / 4.0 + k / 12.0);
                [tank * a.cos(), tank * a.sin()]
            };
            let (fold, far) = (corner(0.0), corner(side));
            let end = [0, 1].map(|a| fold[a] + (far[a] - fold[a]) * REACH);
            let half = [point(fold, Y[0]), point(end, Y[0]), point(fold, Y[1])];
            let out = [fold[0] + far[0], 0.0, fold[1] + far[1]];
            paint(m, budget, &half, out, reach, swatch::DARK_BLUE);
        }
    }
}

/// The oil rig: the platform on its legs, the derrick, the crane, the hut, the helipad and the
/// flag.
///
/// Everything a film meets on the deck keeps its place on the platform ([`PLATFORM`]); only the
/// derrick rises above it and only the crane reaches past it. `far` keeps every mass in its place
/// and reach, so nothing moves when the near version takes over.
fn oil_rig(b: Box3, far: bool, budget: &mut Budget, m: &mut Model) {
    let low = b.point_at([0.0, 0.0, 1.0 - PLATFORM[1]]);
    let Ok(p) = Box3::try_new(low, b.point_at([1.0, PLATFORM[0], 1.0])) else {
        return;
    };
    rig_deck(p, budget, m);
    derrick(p, far, budget, m);
    rig_legs(p, far, budget, m);
    helipad(p, DECK_Y[1], far, budget, m);
    if far {
        far_hut(p, DECK_Y[1], budget, m);
        crane(p, b.min()[2], far, budget, m);
        return;
    }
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
    let flag = facing(&pennant, [1.0, 0.0, 0.0]).two_sided();
    add(m, budget, flag, swatch::DARK_RED);
    crane(p, b.min()[2], far, budget, m);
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

/// The open sides of an upright `N`-sided post of radius `r` metres at the platform shares `x` and
/// `z`, over the height shares `y`.
fn post<const N: usize>(p: Box3, [x, z]: [f32; 2], y: [f32; 2], r: f32) -> Solid {
    let ring = |y: f32| -> [[f32; 3]; N] {
        let c = p.point_at([x, y, z]);
        core::array::from_fn(|k| {
            let a = TAU * k as f32 / N as f32;
            [c[0] + r * a.cos(), c[1], c[2] + r * a.sin()]
        })
    };
    skin(ring(y[0]), ring(y[1]), p.point_at([x, 0.0, z]))
}

/// Six thick red legs with grey collars, and diagonal braces between them on all four sides; `far`
/// keeps the legs alone, three-sided.
fn rig_legs(p: Box3, far: bool, budget: &mut Budget, m: &mut Model) {
    const X: [f32; 3] = [0.04, 0.5, 0.96];
    const Z: [f32; 2] = [0.06, 0.94];
    /// Where a leg's red gives way to its collar.
    const COLLAR: f32 = 0.235;
    let width = p.width();
    if far {
        let mut red = Solid::default();
        for x in X {
            for z in Z {
                red.append(post::<3>(p, [x, z], [0.0, DECK_Y[0]], width * 0.022));
            }
        }
        add(m, budget, red, swatch::RED);
        return;
    }
    let (mut red, mut collars) = (Solid::default(), Solid::default());
    for x in X {
        for z in Z {
            red.append(post::<6>(p, [x, z], [0.0, COLLAR], width * 0.017));
            collars.append(post::<6>(p, [x, z], [COLLAR, DECK_Y[0]], width * 0.021));
        }
    }
    add(m, budget, red, swatch::RED);
    add(m, budget, collars, STEEL);
    let mut braces = Solid::default();
    let mut brace = |from: [f32; 2], to: [f32; 2]| {
        // High enough at the foot for the boat LIBERTY moors under the `-x` side.
        let low = p.point_at([from[0], 0.12, from[1]]);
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

/// The derrick: a stout lattice narrowing upward, crossed in every bay, with a yellow band, a red
/// one near the top and a crown block, over a drill string that runs down to the sea. `far` draws
/// straight legs, one cross a side, and the bands and crown.
fn derrick(p: Box3, far: bool, budget: &mut Budget, m: &mut Model) {
    /// The foot's middle and half size on the platform. Films place the foot: ACT1, FLASH, PREVW
    /// and HISTOFLY stand cameras where the game's derrick is and film toward `-x`, so ours stands
    /// behind them; FLYARCH pans past its `-x`, `-z` leg, and PITJET3B flies a biplane close past
    /// its `+x`, `+z` one. PITTJET2 flies a wing over it at 20 m, so the box's top stays under that.
    const CENTRE: [f32; 2] = [0.798, 0.314];
    const HALF: [f32; 2] = [0.0864, 0.1184];
    /// The sizes at the knee and at the top as shares of the foot's: the legs lean in to the knee
    /// and rise steeper above it.
    const KNEE: f32 = 0.52;
    const TAPER: f32 = 0.34;
    /// The heights of the lattice's levels, as shares of the derrick's; the second is the knee, over
    /// the jet PITJET3B flies through the foot.
    const LEVELS: [f32; 4] = [0.0, 0.61, 0.79, 0.97];
    /// The height of a colour band.
    const BAND: f32 = 0.038;
    let width = p.width();
    let axis = p.point_at([CENTRE[0], 0.0, CENTRE[1]]);
    let top = 1.0 / PLATFORM[0];
    // The four corners at share `t` of the height, `grow` times as far out as the legs.
    let ring = |t: f32, grow: f32| {
        let s = if t < LEVELS[1] {
            1.0 - (1.0 - KNEE) * t / LEVELS[1]
        } else {
            KNEE - (KNEE - TAPER) * (t - LEVELS[1]) / (1.0 - LEVELS[1])
        } * grow;
        let y = DECK_Y[1] + (top - DECK_Y[1]) * t;
        [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]]
            .map(|[x, z]| p.point_at([CENTRE[0] + x * HALF[0] * s, y, CENTRE[1] + z * HALF[1] * s]))
    };
    // A square collar around the lattice from `t[0]` to `t[1]`, closed but when `far`.
    let collar = |t: [f32; 2], grow: f32| {
        let (low, high) = (ring(t[0], grow), ring(t[1], grow));
        let mut out = skin(low, high, axis);
        if !far {
            out.append(facing(&low, [0.0, -1.0, 0.0]));
            out.append(facing(&high, [0.0, 1.0, 0.0]));
        }
        out
    };
    let bands = [
        ([LEVELS[1], LEVELS[1] + BAND], 1.2, swatch::YELLOW),
        (
            [LEVELS[2] - BAND / 2.0, LEVELS[2] + BAND / 2.0],
            1.2,
            swatch::RED,
        ),
        ([LEVELS[3], 1.0], 1.25, DERRICK),
    ];
    let faces = [[0.0, -1.0], [1.0, 0.0], [0.0, 1.0], [-1.0, 0.0]];
    if far {
        let (low, high) = (ring(0.0, 1.0), ring(LEVELS[3], 1.0));
        let mut lattice = Solid::default();
        for (k, [x, z]) in faces.into_iter().enumerate() {
            let next = (k + 1) % 4;
            // Each leg faces out from its corner.
            let out = [low[k][0] - axis[0], 0.0, low[k][2] - axis[2]];
            lattice.append(ribbon(low[k], high[k], unit(out), width * 0.006));
            for (a, c) in [(low[k], high[next]), (low[next], high[k])] {
                let side = unit(cross(along(c, a, -1.0), [x, 0.0, z]));
                let w = width * 0.0045;
                let quad = [
                    along(a, side, w),
                    along(c, side, w),
                    along(c, side, -w),
                    along(a, side, -w),
                ];
                lattice.append(facing(&quad, [x, 0.0, z]));
            }
        }
        add(m, budget, lattice, DERRICK);
        for (t, grow, colour) in bands {
            add(m, budget, collar(t, grow), colour);
        }
        return;
    }
    let mut lattice = Solid::default();
    for t in [[LEVELS[0], LEVELS[1]], [LEVELS[1], LEVELS[3]]] {
        for (foot, head) in ring(t[0], 1.0).into_iter().zip(ring(t[1], 1.0)) {
            lattice.append(bar(foot, head, width * 0.0055));
        }
    }
    for (bay, (&low, &high)) in LEVELS.iter().zip(LEVELS.iter().skip(1)).enumerate() {
        let (low, high) = (ring(low, 1.0), ring(high, 1.0));
        for (k, [x, z]) in faces.into_iter().enumerate() {
            let next = (k + 1) % 4;
            // The foot is open but for the `-z` face, the doors pipe is hauled in by: PITJET3B flies
            // a jet through them, under the short braces in the top corners.
            if bay == 0 && z >= 0.0 {
                let shoulder = ring(0.45, 1.0);
                for (from, to) in [(k, next), (next, k)] {
                    let head = lerp(high[from], high[to], 0.3);
                    lattice.append(ribbon(shoulder[from], head, [x, 0.0, z], width * 0.0036));
                }
                continue;
            }
            for (a, c) in [
                (high[k], high[next]),
                (low[k], high[next]),
                (low[next], high[k]),
            ] {
                lattice.append(ribbon(a, c, [x, 0.0, z], width * 0.0036));
            }
        }
    }
    add(m, budget, lattice, DERRICK);
    for (t, grow, colour) in bands {
        add(m, budget, collar(t, grow), colour);
    }
    let string = bar(
        p.point_at([CENTRE[0], 0.0, CENTRE[1]]),
        p.point_at([CENTRE[0], 1.0, CENTRE[1]]),
        width * 0.008,
    );
    add(m, budget, string, STEEL);
}

/// The crane by the `-z` side, behind the derrick from the helipad: a cab on a pedestal, and a
/// yellow lattice boom leaning out over the `+x`, `-z` corner with a hook on its cable. `edge` is
/// how far toward `-z` it reaches. Films park on and fly over the deck's other sides. `far` draws
/// the cab, a solid boom, its cable and the block at its tip.
fn crane(p: Box3, edge: f32, far: bool, budget: &mut Budget, m: &mut Model) {
    /// The pedestal's middle on the platform.
    const AT: [f32; 2] = [0.875, 0.062];
    /// The cab's floor and roof.
    const CAB_Y: [f32; 2] = [0.53, 0.605];
    /// Half the width of the block at the boom's tip and of the hook.
    const BLOCK: [f32; 2] = [0.0095, 0.008];
    let width = p.width();
    // The boom leans halfway between `+x` and `-z`.
    let ahead = [FRAC_1_SQRT_2, 0.0, -FRAC_1_SQRT_2];
    let aside = [FRAC_1_SQRT_2, 0.0, FRAC_1_SQRT_2];
    // `f` ahead of the pedestal and `s` aside, as shares of the width, at height share `y`.
    let at = |f: f32, y: f32, s: f32| {
        let foot = p.point_at([AT[0], y, AT[1]]);
        along(along(foot, ahead, f * width), aside, s * width)
    };
    let base = at(0.0, 0.0, 0.0);
    let reach = (base[2] - edge) / (width * FRAC_1_SQRT_2) - 2.0 * BLOCK[0];
    // A block turned with the boom, from `f[0]` to `f[1]` and half `half` wide, closed but when
    // `far`.
    let block = |f: [f32; 2], y: [f32; 2], half: f32| {
        let ring = |y: f32| {
            [
                at(f[0], y, -half),
                at(f[1], y, -half),
                at(f[1], y, half),
                at(f[0], y, half),
            ]
        };
        let (low, high) = (ring(y[0]), ring(y[1]));
        let mut out = skin(low, high, at(f32::midpoint(f[0], f[1]), 0.0, 0.0));
        if !far {
            out.append(facing(&low, [0.0, -1.0, 0.0]));
            out.append(facing(&high, [0.0, 1.0, 0.0]));
        }
        out
    };
    let tip = at(reach, 0.91, 0.0);
    if far {
        let cab = block([-0.03, 0.024], [DECK_Y[1], CAB_Y[1]], 0.024);
        add(m, budget, cab, swatch::YELLOW);
        let boom = bar(at(0.01, CAB_Y[1], 0.0), tip, width * 0.007);
        add(m, budget, boom, swatch::YELLOW);
        let cable = ribbon(at(reach, 0.66, 0.0), tip, aside, width * 0.0022);
        add(m, budget, cable, swatch::BLACK);
        let head = block(
            [reach - BLOCK[0], reach + BLOCK[0]],
            [0.897, 0.922],
            BLOCK[0],
        );
        add(m, budget, head, swatch::RED);
        return;
    }
    let pedestal = bar(
        at(0.0, DECK_Y[1], 0.0),
        at(0.0, CAB_Y[0], 0.0),
        width * 0.014,
    );
    add(m, budget, pedestal, STEEL);
    add(
        m,
        budget,
        block([-0.03, 0.024], CAB_Y, 0.024),
        swatch::YELLOW,
    );
    // The boom: two chords a side, wide at the foot and closing on the tip, braced in a zigzag.
    let mut boom = Solid::default();
    for side in [-1.0, 1.0] {
        let end = along(tip, aside, side * width * 0.0045);
        let under = at(0.03, CAB_Y[0] + 0.02, side * 0.015);
        let over = at(0.01, CAB_Y[1], side * 0.015);
        boom.append(bar(under, end, width * 0.0036));
        boom.append(bar(over, end, width * 0.0036));
        for k in 0..4 {
            let (s, t) = (k as f32 / 5.0, (k + 1) as f32 / 5.0);
            let (a, c) = if k % 2 == 0 {
                (over, under)
            } else {
                (under, over)
            };
            boom.append(ribbon(
                lerp(a, end, s),
                lerp(c, end, t),
                aside,
                width * 0.0028,
            ));
        }
    }
    let mast = at(-0.033, 0.73, 0.0);
    boom.append(bar(at(-0.013, CAB_Y[1], 0.0), mast, width * 0.004));
    add(m, budget, boom, swatch::YELLOW);
    let hook = [0.64, 0.675];
    let mut lines = bar(mast, tip, width * 0.0016);
    lines.append(bar(at(reach, hook[1], 0.0), tip, width * 0.0016));
    add(m, budget, lines, swatch::BLACK);
    for (y, half) in [([0.897, 0.922], BLOCK[0]), (hook, BLOCK[1])] {
        add(
            m,
            budget,
            block([reach - half, reach + half], y, half),
            swatch::RED,
        );
    }
}

/// The helipad toward `-x`: an octagonal green pad with a pale rim, a yellow circle and a white `H`.
///
/// Rim and pad share a level without overlapping; the circle and the `H` lie one step above it.
/// `far` drops the rim's edge and draws the circle eight-sided.
fn helipad(b: Box3, deck: f32, far: bool, budget: &mut Budget, m: &mut Model) {
    const CENTRE: [f32; 2] = [0.13, 0.74];
    /// The octagon's and the green's circumradius, as shares of the width.
    const RIM: [f32; 2] = [0.13, 0.115];
    /// The circle's inner and outer radius.
    const CIRCLE: [f32; 2] = [0.058, 0.072];
    /// Half the size of the `H` along `x` and `z`, and half its stroke.
    const LETTER: [f32; 2] = [0.034, 0.023];
    const STROKE: f32 = 0.0065;
    /// How far off the pad a mark's outline may lie, in metres.
    const PAD_REACH: f32 = 0.06;
    let width = b.width();
    // `dx` and `dz`, as shares of the width, from the pad's middle at height share `y`.
    let at = |dx: f32, y: f32, dz: f32| {
        let c = b.point_at([CENTRE[0], y, CENTRE[1]]);
        [c[0] + dx * width, c[1], c[2] + dz * width]
    };
    let octagon = |r: f32, y: f32| -> [[f32; 3]; 8] {
        core::array::from_fn(|k| {
            let a = FRAC_PI_8 + TAU * k as f32 / 8.0;
            at(r * a.cos(), y, r * a.sin())
        })
    };
    let (pad, paint_y) = (deck + 0.004, deck + 0.006);
    let mut rim = annulus(octagon(RIM[1], pad), octagon(RIM[0], pad), true);
    if !far {
        rim.append(skin(
            octagon(RIM[0], deck),
            octagon(RIM[0], pad),
            at(0.0, deck, 0.0),
        ));
    }
    add(m, budget, rim, PAD_RIM);
    let green = facing(&octagon(RIM[1], pad), [0.0, 1.0, 0.0]);
    let has_pad = add(m, budget, green, PAD);
    // Paint on steel, not grass or sand.
    m.ground(GroundKind::Plain, |c| {
        c == PAD.0 || c == PAD_RIM.0 || c == swatch::YELLOW.0
    });
    // The circle and the `H` are paint on the pad.
    if !has_pad {
        return;
    }
    let sides = if far { 8 } else { 16 };
    let corner = |r: f32, k: usize| {
        let turn = if far { FRAC_PI_8 } else { 0.0 };
        let a = turn + TAU * (k % sides) as f32 / sides as f32;
        at(r * a.cos(), paint_y, r * a.sin())
    };
    for k in 0..sides {
        let ring = [
            corner(CIRCLE[0], k),
            corner(CIRCLE[0], k + 1),
            corner(CIRCLE[1], k + 1),
            corner(CIRCLE[1], k),
        ];
        paint(m, budget, &ring, [0.0, 1.0, 0.0], PAD_REACH, swatch::YELLOW);
    }
    // The two legs of the `H` run along `x`, its bar along `z`.
    let [x, z] = LETTER;
    for (from, to) in [
        ([-x, -z], [x, -z]),
        ([-x, z], [x, z]),
        ([0.0, STROKE - z], [0.0, z - STROKE]),
    ] {
        let [from, to] = [from, to].map(|[dx, dz]| at(dx, paint_y, dz));
        let ring = stripe(from, to, width * STROKE);
        paint(m, budget, &ring, [0.0, 1.0, 0.0], PAD_REACH, swatch::WHITE);
    }
}

/// The corners of a level stripe of half-width `half` metres from `from` to `to`.
fn stripe(from: [f32; 3], to: [f32; 3], half: f32) -> [[f32; 3]; 4] {
    let (dx, dz) = (to[0] - from[0], to[2] - from[2]);
    let scale = half / dx.hypot(dz).max(f32::EPSILON);
    let (sx, sz) = (-dz * scale, dx * scale);
    let side = |p: [f32; 3], sign: f32| [p[0] + sign * sx, p[1], p[2] + sign * sz];
    [
        side(from, -1.0),
        side(to, -1.0),
        side(to, 1.0),
        side(from, 1.0),
    ]
}

/// The hut's walls on the platform, its eaves and its ridge.
const HUT_X: [f32; 2] = [0.25, 0.37];
const HUT_Z: [f32; 2] = [0.03, 0.24];
const HUT_Y: [f32; 2] = [0.57, 0.66];

/// The hut from far off: tan walls under a pyramid roof.
fn far_hut(b: Box3, deck: f32, budget: &mut Budget, m: &mut Model) {
    let ring =
        |y: f32| [[0, 0], [1, 0], [1, 1], [0, 1]].map(|[x, z]| b.point_at([HUT_X[x], y, HUT_Z[z]]));
    let axis = b.point_at([
        f32::midpoint(HUT_X[0], HUT_X[1]),
        HUT_Y[1],
        f32::midpoint(HUT_Z[0], HUT_Z[1]),
    ]);
    let eaves = ring(HUT_Y[0]);
    add(m, budget, skin(ring(deck), eaves, axis), HUT);
    let mut cap = Solid::default();
    for (&p, &q) in eaves.iter().zip(eaves.iter().cycle().skip(1)) {
        cap.append(facing(&[p, q, axis], [0.0, 1.0, 0.0]));
    }
    add(m, budget, cap, swatch::ROOF_WOOD);
}

/// The hut: tan walls under a gable, with a door and a window to `+z` and two windows on each
/// long side.
fn hut(b: Box3, deck: f32, budget: &mut Budget, m: &mut Model) {
    const X: [f32; 2] = HUT_X;
    /// How far off its wall a mark's outline may lie, in metres.
    const HUT_REACH: f32 = 0.08;
    const Z: [f32; 2] = HUT_Z;
    const EAVES: f32 = HUT_Y[0];
    /// How far off its wall a window's outline is set, as a share; the decal itself lies on the wall.
    const PROUD: f32 = 0.0015;
    let (lo, hi) = ([X[0], deck, Z[0]], [X[1], EAVES, Z[1]]);
    let has_walls = add_box(m, budget, b, lo, hi, HUT);
    if let Ok(top) = Box3::try_new(
        b.point_at([X[0] - 0.01, EAVES, Z[0] - 0.01]),
        b.point_at([X[1] + 0.01, HUT_Y[1], Z[1] + 0.01]),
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
    if !has_walls {
        return;
    }
    let front = Z[1] + PROUD;
    let on_front = |x: [f32; 2], y: [f32; 2]| {
        let ring = [[x[0], y[0]], [x[1], y[0]], [x[1], y[1]], [x[0], y[1]]];
        ring.map(|[x, y]| b.point_at([x, y, front]))
    };
    let out = [0.0, 0.0, 1.0];
    let door = on_front([0.27, 0.295], [deck, 0.535]);
    paint(m, budget, &door, out, HUT_REACH, swatch::DARK_WOOD);
    let pane = on_front([0.315, 0.35], [0.505, 0.54]);
    paint(m, budget, &pane, out, HUT_REACH, WINDOW);
    for (x, out) in [(X[0] - PROUD, -1.0), (X[1] + PROUD, 1.0)] {
        for z in [0.07, 0.155] {
            let ring = [[0.505, z], [0.505, z + 0.045], [0.54, z + 0.045], [0.54, z]];
            let ring = ring.map(|[y, z]| b.point_at([x, y, z]));
            paint(m, budget, &ring, [out, 0.0, 0.0], HUT_REACH, WINDOW);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_overlap::coplanar_colour_overlaps;
    use crate::testing::{CheckOpts, check_recipe, check_rows, corners_in, recipe_case};
    use stunt_core::world::OpenModelMesh;

    fn site(size: [f32; 3]) -> Site {
        Site {
            size,
            seed: 0,
            budget: 790,
        }
    }

    fn corners(kind: Kind, size: [f32; 3], colour: Colour) -> Vec<[f32; 3]> {
        let mut m = Model::new();
        Tower::build(
            &Params {
                kind,
                features: Vec::new(),
            },
            &site(size),
            &mut m,
        );
        corners_in(&m.finish_with(size, Tower::FIT), colour)
    }

    #[test]
    fn towers_fill_their_box_within_their_budget() {
        let cases = [
            recipe_case("watch", r#"{ kind = "watch" }"#),
            recipe_case("storage-tank", r#"{ kind = "storage_tank" }"#),
        ];
        // The water tower's braced legs, the rig's crane, the mast's, lookout's and crane's feet and
        // the control layouts, drawn in metres, fit their rows' own boxes only; the two larger tanks
        // run short of triangles before their outermost pieces.
        check_rows::<Tower>(
            &[
                (
                    recipe_case("water-tank", r#"{ kind = "water_tank" }"#),
                    &[
                        ([3.4, 7.8, 3.4], (38, 0)),
                        ([4.0, 8.1, 4.0], (2, 0)),
                        ([2.44, 5.38, 2.44], (58, 0)),
                    ],
                ),
                (
                    recipe_case("oil-rig", r#"{ kind = "oil_rig" }"#),
                    &[(RIG, (79, 4)), (RIG, (79, 0)), (RIG, (10, 0))],
                ),
                (
                    recipe_case("radio-mast", r#"{ kind = "radio_mast" }"#),
                    &[([3.56, 20.15, 3.56], (20, 0))],
                ),
                (
                    recipe_case("lookout", r#"{ kind = "lookout" }"#),
                    &[([1.06, 2.66, 1.06], (76, 0))],
                ),
                (
                    recipe_case("tower-crane", r#"{ kind = "tower_crane" }"#),
                    &[([1.5, 5.0, 4.76], (20, 0))],
                ),
                (
                    recipe_case("control", r#"{ kind = "control", features = ["wings"] }"#),
                    &[([40.0, 12.0, 40.0], (78, 1))],
                ),
                (
                    recipe_case("annex", r#"{ kind = "control", features = ["annex"] }"#),
                    &[([12.0, 12.0, 4.0], (50, 1))],
                ),
                (
                    recipe_case(
                        "terminal",
                        r#"{ kind = "control", features = ["terminal"] }"#,
                    ),
                    &[([13.0, 8.2, 5.7], (96, 1)), ([10.0, 7.32, 6.0], (20, 0))],
                ),
            ],
            CheckOpts {
                fit: Tower::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
        check_recipe::<Tower>(
            &cases,
            // Each row's `(tris, near)`.
            &[
                (2, 0),
                (6, 0),
                (10, 0),
                (14, 0),
                (20, 0),
                (34, 0),
                (38, 1),
                (46, 1),
                (50, 1),
                (58, 0),
                (76, 0),
                (78, 1),
                (79, 0),
                (79, 4),
                (96, 1),
            ],
            CheckOpts {
                fit: Tower::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn the_newer_kinds_paint_no_two_colours_on_one_face() {
        for (params, size, row) in [
            (
                r#"{ kind = "control", features = ["annex"] }"#,
                [12.0, 12.0, 4.0],
                500,
            ),
            (
                r#"{ kind = "control", features = ["terminal"] }"#,
                [13.0, 8.2, 5.7],
                960,
            ),
            (r#"{ kind = "watch" }"#, [1.22, 5.49, 1.22], 340),
            (r#"{ kind = "tower_crane" }"#, [1.5, 5.0, 4.75], 200),
            (r#"{ kind = "storage_tank" }"#, [4.0, 1.5, 4.0], 460),
        ] {
            let mesh = build_row(
                Tower::NAME,
                toml::from_str(&format!("p = {params}"))
                    .map(|t: toml::Table| t["p"].clone())
                    .expect("params parse"),
                &Site {
                    size,
                    seed: 0,
                    budget: row,
                },
            )
            .expect("builds");
            assert_eq!(
                coplanar_colour_overlaps(&mesh, 1e-4),
                Vec::<String>::new(),
                "{params}"
            );
        }
    }

    #[test]
    fn no_piece_is_dropped_at_a_rows_budget() {
        for (kind, size, tris, near) in [
            (Kind::OilRig, RIG, 79, 4),
            (Kind::OilRig, RIG, 79, 0),
            (Kind::OilRig, RIG, 10, 0),
            (Kind::WaterTank, TANK, 58, 0),
        ] {
            let count = |budget| {
                let mut m = Model::new();
                Tower::build(
                    &Params {
                        kind,
                        features: Vec::new(),
                    },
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
            // A low-detail row draws the far form, so its whole is that form's.
            let whole = if Detail::from_budget(row).tier == DetailTier::Low {
                299
            } else {
                100_000
            };
            assert_eq!(count(row), count(whole), "{kind:?} is over its {row}");
            eprintln!("{kind:?} {row}: {} tris", count(row));
        }
    }

    /// The rows' own box: the game's platform and the room the derrick and the crane take.
    const RIG: [f32; 3] = [33.58, 19.5, 24.7];
    /// The platform's middle in that box, whose crane reaches past its `-z` side.
    const PLATFORM_Z: f32 = (24.7 - 23.64) / 2.0;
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

    /// The far rig's masses stand where the near rig's do, so nothing moves at the swap.
    #[test]
    fn the_far_rig_keeps_the_near_rigs_reach_and_masses() {
        let mesh = |tris, near| {
            let mut m = Model::new();
            let site = Site {
                size: RIG,
                seed: 0,
                budget: budget(tris, near),
            };
            Tower::build(
                &Params {
                    kind: Kind::OilRig,
                    features: Vec::new(),
                },
                &site,
                &mut m,
            );
            // Unstretched, so a mass that falls short of the near rig's reach shows.
            m.finish_with(RIG, FitMode::Exact)
        };
        let (close, far) = (mesh(79, 4), mesh(10, 0));
        assert!(far.triangles.len() <= budget(10, 0) as usize);
        let points = |mesh: &OpenModelMesh, colour: Colour| -> Vec<[f32; 3]> {
            let wanted = mesh.triangles.iter().zip(&mesh.corner_colours);
            wanted
                .filter(|(_, c)| c[0] == colour.0)
                .flat_map(|((t, _), _)| *t)
                .collect()
        };
        for colour in [
            swatch::RED,
            swatch::YELLOW,
            swatch::WHITE,
            PAD,
            DERRICK,
            DECK,
        ] {
            let [a, b] = [&close, &far].map(|mesh| span(&points(mesh, colour)));
            for end in 0..2 {
                for axis in 0..3 {
                    let off = (a[end][axis] - b[end][axis]).abs();
                    assert!(off < 0.8, "{colour:?} moved {off} m on axis {axis}");
                }
            }
        }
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
            PLATFORM_Z + 0.24 * 23.64,
            "the pad's middle, z",
        );
        let [lo, hi] = span(&corners(Kind::OilRig, RIG, HUT));
        near(lo[0], left + 0.24 * 33.58, "the hut's -x side");
        near(hi[2], PLATFORM_Z - 0.25 * 23.64, "the hut's +z side");
    }

    #[test]
    fn the_derrick_towers_over_the_platform() {
        let [lo, hi] = span(&corners(Kind::OilRig, RIG, DERRICK));
        near(hi[1], RIG[1], "the derrick's top");
        assert!((lo[1] - 0.46 * 18.9).abs() < 0.2, "the derrick floats");
        assert!(hi[1] - lo[1] > 10.2, "the derrick is lower than the game's");
        let at = |y: f32| {
            let slice = corners(Kind::OilRig, RIG, DERRICK);
            let slice: Vec<_> = slice
                .into_iter()
                .filter(|p| (p[1] - y).abs() < 0.8)
                .collect();
            let [lo, hi] = span(&slice);
            hi[0] - lo[0]
        };
        assert!(at(lo[1]) > 2.0 * at(hi[1]), "the derrick does not narrow");
    }

    /// Nothing but the pad, its marking and the flag stands over the pad, at any height.
    #[test]
    fn nothing_overhangs_the_helipad() {
        let left = -RIG[0] / 2.0;
        let pad =
            |p: &[f32; 3]| p[0] < left + 0.21 * 33.58 && p[2] > PLATFORM_Z && p[1] > 0.47 * 18.9;
        for colour in [DERRICK, swatch::YELLOW, swatch::RED, swatch::BLACK, HUT] {
            let over = corners(Kind::OilRig, RIG, colour);
            assert!(!over.iter().any(pad), "{colour:?} is over the helipad");
        }
    }

    /// The crane leans out past the deck's `-z` side, its hook on a cable under the tip.
    #[test]
    fn the_crane_hangs_its_hook_past_the_deck() {
        let past = |p: &[f32; 3]| p[2] < PLATFORM_Z - 23.64 / 2.0 - 0.5;
        let line = corners(Kind::OilRig, RIG, swatch::BLACK);
        let cable: Vec<_> = line.into_iter().filter(past).collect();
        let [low, high] = span(&cable);
        assert!(high[1] - low[1] > 3.5, "no hanging cable");
        let hook = corners(Kind::OilRig, RIG, swatch::RED);
        assert!(
            hook.iter().any(|p| past(p) && (p[1] - low[1]).abs() < 1.0),
            "no hook at the cable's end"
        );
        let boom = corners(Kind::OilRig, RIG, swatch::YELLOW);
        assert!(boom.iter().any(past), "no boom past the deck");
    }

    /// ACT1, FLASH, PREVW and HISTOFLY film toward `-x` from these spots, in metres from the
    /// platform's middle at the sea: the derrick and crane stand clear behind them.
    #[test]
    fn the_derrick_and_crane_stand_behind_the_films_cameras() {
        for colour in [DERRICK, swatch::YELLOW, swatch::BLACK] {
            for p in corners(Kind::OilRig, RIG, colour) {
                for lens in [[6.4, 20.5, 0.0], [7.2, 16.7, 0.9], [4.5, 11.5, 0.4]] {
                    let [x, y, z] = [p[0] - lens[0], p[1] - lens[1], p[2] - PLATFORM_Z - lens[2]];
                    let ahead = p[1] > 9.0 && x < -0.5;
                    assert!(
                        !ahead && x.hypot(y).hypot(z) > 2.0,
                        "{colour:?} at {p:?} is by the camera at {lens:?}"
                    );
                }
            }
        }
    }

    /// PITJET3B's biplane passes the derrick this close to its `+x`, `+z` corner: the line on the
    /// deck its near wing tip keeps outside, at the heights it fills.
    #[test]
    fn the_derrick_and_crane_clear_the_biplanes_path() {
        for colour in [DERRICK, swatch::YELLOW, swatch::RED, swatch::BLACK, STEEL] {
            for p in corners(Kind::OilRig, RIG, colour) {
                let across = 0.69 * p[0] + 0.72 * (p[2] - PLATFORM_Z);
                let clear = !(11.5..14.5).contains(&p[1]) || across < 7.6;
                assert!(clear, "{colour:?} at {p:?} is in the biplane's path");
            }
        }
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

    /// The derrick's foot has no brace across the middle of its `-x`, `+x` and `+z` faces: a film
    /// flies through them.
    #[test]
    fn the_derricks_doors_are_open() {
        let derrick = corners(Kind::OilRig, RIG, DERRICK);
        let middle = [
            -RIG[0] / 2.0 + 0.798 * 33.58,
            PLATFORM_Z + (0.314 - 0.5) * 23.64,
        ];
        let across = derrick.as_chunks::<3>().0.iter().filter(|t| {
            let c = [0, 1, 2].map(|a| t.iter().map(|p| p[a]).sum::<f32>() / 3.0);
            let (x, z) = (c[0] - middle[0], c[2] - middle[1]);
            (9.5..15.2).contains(&c[1]) && z > -1.7 && x.abs().min(z.abs()) < 0.7
        });
        assert_eq!(across.count(), 0, "a brace crosses a door");
    }

    /// The emblem shows on all four sides, on the tank and nowhere else.
    #[test]
    fn an_emblem_faces_each_side_of_the_tank() {
        let tank = span(&corners(Kind::WaterTank, TANK, CREAM));
        let emblem = corners(Kind::WaterTank, TANK, swatch::DARK_BLUE);
        for (axis, sign) in [(0, 1.0), (0, -1.0), (2, 1.0), (2, -1.0)] {
            let side = emblem.iter().filter(|p| p[axis] * sign > 0.7).count();
            assert!(side > 0, "no emblem on axis {axis} {sign}");
        }
        let [lo, hi] = span(&emblem);
        assert!(lo[1] > 3.5 && hi[1] < tank[1][1], "off the tank");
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
            top > 0.5 * 18.0 * PLATFORM[0],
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
        let pad = corners(Kind::OilRig, size, PAD);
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
