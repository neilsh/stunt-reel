//! Structural towers (#2338): a tank or a rig on legs.
//!
//! Each kind builds in the box's own orientation: the water tank is a blue drum closed by a
//! conical roof on four splayed legs, and the oil rig is a deck on thin legs carrying a light
//! lattice derrick toward `+x`, a hut toward `-z`, and a red helipad and a flag toward `-x` and
//! `+z`. Kind is the only row parameter.

use core::f32::consts::{FRAC_PI_8, TAU};

use serde::Deserialize;

use crate::parts::cable::strut;
use crate::parts::post::post_row;
use crate::parts::roof::{Roof, roof};
use crate::parts::truss::{Pattern, lattice_tower};
use crate::parts::wall::Plan;
use crate::prelude::*;
use crate::solid::{BottomCap, PrismSpec, SideShading, facing, prism};

/// The structural tower recipe.
#[derive(Clone, Copy, Debug)]
pub struct Tower;

/// Which tower a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A blue water tank under a conical roof on four splayed, ring-braced legs.
    WaterTank,
    /// An offshore platform: a deck on thin legs with a derrick, hut, helipad and flag.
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

/// The tank's bright blue shell, never on a level face.
const TANK: Colour = Colour::hex(0x1e_9c_f0);
/// The tank's conical roof, a slate that does not draw as water.
const TANK_ROOF: Colour = Colour::hex(0x6e_72_78);
/// The legs, braces and flag pole of both kinds.
const STEEL: Colour = Colour::hex(0x8a_8a_8a);
/// The rig's grey deck; it snaps blue-grey, and a warmer one snaps to a timber brown.
const DECK: Colour = Colour::hex(0x6e_64_60);
/// The rig's grey derrick.
const DERRICK: Colour = Colour::hex(0xa8_a8_a8);
/// The hut's pale blue window panes.
const WINDOW: Colour = Colour::hex(0x9a_b4_d2);
/// The hut's tan walls.
const HUT: Colour = Colour::hex(0xaa_82_5f);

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

/// Adds a square member of half-width `half` metres between the shares `from` and `to` of `b`.
fn member(
    m: &mut Model,
    budget: &mut Budget,
    b: Box3,
    from: [f32; 3],
    to: [f32; 3],
    half: f32,
    colour: Colour,
) {
    m.try_add(
        budget,
        strut(b.point_at(from), b.point_at(to), half, colour),
    );
}

/// The corners of an octagon of half extents `rx`, `rz` (shares) about the box axis at height
/// share `y`, its sides facing the axes.
fn octagon(b: Box3, rx: f32, rz: f32, y: f32) -> [[f32; 3]; 8] {
    core::array::from_fn(|k| {
        let a = FRAC_PI_8 + TAU * k as f32 / 8.0;
        b.point_at([0.5 + rx * a.cos(), y, 0.5 + rz * a.sin()])
    })
}

/// The side faces alone of an octagonal drum between height shares `y`, open at both ends.
fn drum_shell(b: Box3, rx: f32, rz: f32, y: [f32; 2]) -> Solid {
    let low = octagon(b, rx, rz, y[0]);
    let high = octagon(b, rx, rz, y[1]);
    let axis = b.point_at([0.5, y[0], 0.5]);
    let mut shell = Solid::default();
    let low_next = low.iter().cycle().skip(1);
    let high_next = high.iter().cycle().skip(1);
    for (((a, b_low), c), d) in low.iter().zip(low_next).zip(high_next).zip(&high) {
        let out = [
            f32::midpoint(a[0], b_low[0]) - axis[0],
            0.0,
            f32::midpoint(a[2], b_low[2]) - axis[2],
        ];
        shell.append(facing(&[*a, *b_low, *c, *d], out));
    }
    shell
}

/// An octagonal cone with no floor, its foot half extents `rx`, `rz` (shares) at height share
/// `y[0]` and its apex at `y[1]`.
fn cone(b: Box3, rx: f32, rz: f32, y: [f32; 2]) -> Solid {
    let [width, height, length] = b.size();
    prism(PrismSpec {
        sides: 8,
        top_radius: 0.0,
        phase_radians: FRAC_PI_8,
        side_shading: SideShading::Faceted,
        bottom_cap: BottomCap::Open,
    })
    .scale([rx * width, (y[1] - y[0]) * height, rz * length])
    .translate(b.point_at([0.5, y[0], 0.5]))
}

/// The water tank: legs, tank shell, roof, white band, underside, ring brace and ladder.
///
/// The `x` shares are a little wider than the `z` ones, so the design has a long axis.
fn water_tank(b: Box3, budget: &mut Budget, m: &mut Model) {
    const FEET: [[f32; 2]; 4] = [[0.09, 0.10], [0.91, 0.10], [0.91, 0.90], [0.09, 0.90]];
    const HEADS: [[f32; 2]; 4] = [[0.30, 0.30], [0.70, 0.30], [0.70, 0.70], [0.30, 0.70]];
    const LEG_TOP: f32 = 0.66;
    const BRACE_Y: f32 = 0.34;
    let width = b.width();
    for ([fx, fz], [hx, hz]) in FEET.into_iter().zip(HEADS) {
        member(
            m,
            budget,
            b,
            [fx, 0.0, fz],
            [hx, LEG_TOP, hz],
            width * 0.020,
            STEEL,
        );
    }
    add(m, budget, drum_shell(b, 0.40, 0.39, [0.64, 0.90]), TANK);
    add(m, budget, cone(b, 0.43, 0.42, [0.90, 1.0]), TANK_ROOF);
    add(
        m,
        budget,
        drum_shell(b, 0.406, 0.396, [0.76, 0.80]),
        swatch::WHITE,
    );
    let mut under = octagon(b, 0.40, 0.39, 0.64);
    under.reverse();
    add(m, budget, facing(&under, [0.0, -1.0, 0.0]), STEEL);
    let t = BRACE_Y / LEG_TOP;
    let ring = FEET
        .into_iter()
        .zip(HEADS)
        .map(|([fx, fz], [hx, hz])| [fx + (hx - fx) * t, BRACE_Y, fz + (hz - fz) * t]);
    let ring: Vec<[f32; 3]> = ring.collect();
    for (&from, &to) in ring.iter().zip(ring.iter().cycle().skip(1)) {
        member(m, budget, b, from, to, width * 0.016, STEEL);
    }
    member(
        m,
        budget,
        b,
        [0.5, 0.0, 0.93],
        [0.5, LEG_TOP, 0.86],
        width * 0.012,
        TANK_ROOF,
    );
}

/// The oil rig: legs and deck, then derrick, hut, helipad and flag.
fn oil_rig(b: Box3, budget: &mut Budget, m: &mut Model) {
    const DECK_Y: [f32; 2] = [0.31, 0.46];
    let width = b.width();
    for z in [0.06, 0.94] {
        let row = post_row(
            b.point_at([0.04, 0.0, z]),
            b.point_at([0.96, 0.0, z]),
            3,
            b.height() * DECK_Y[0],
            width * 0.005,
            STEEL,
        );
        m.try_add(budget, row);
    }
    add_box(
        m,
        budget,
        b,
        [0.0, DECK_Y[0], 0.0],
        [1.0, DECK_Y[1], 1.0],
        DECK,
    );
    if let Ok(foot) = Box3::try_new(
        b.point_at([0.61, DECK_Y[1], 0.38]),
        b.point_at([0.77, 1.0, 0.61]),
    ) {
        let derrick = lattice_tower(foot, 0.3, 2, Pattern::Warren, width * 0.0032, DERRICK);
        m.try_add(budget, derrick);
    }
    hut(b, DECK_Y[1], budget, m);
    helipad(b, DECK_Y[1], budget, m);
    member(
        m,
        budget,
        b,
        [0.13, DECK_Y[1], 0.96],
        [0.13, DECK_Y[1] + 0.075, 0.96],
        width * 0.0012,
        STEEL,
    );
    // A two-sided triangular pennant, pointing inward.
    let pennant = [
        b.point_at([0.13, DECK_Y[1] + 0.075, 0.96]),
        b.point_at([0.13, DECK_Y[1] + 0.035, 0.96]),
        b.point_at([0.13, DECK_Y[1] + 0.055, 0.90]),
    ];
    let mut flag = facing(&pennant, [1.0, 0.0, 0.0]);
    flag.append(facing(&pennant, [-1.0, 0.0, 0.0]));
    add(m, budget, flag, swatch::DARK_RED);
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
            (Kind::OilRig, [33.58, 18.9, 23.64], 79, 4),
            (Kind::OilRig, [33.58, 18.9, 23.64], 79, 0),
            (Kind::WaterTank, [2.44, 5.38, 2.44], 58, 0),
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

    #[test]
    fn the_flag_flies_over_the_deck() {
        let red = corners(Kind::OilRig, [30.0, 18.0, 20.0], swatch::DARK_RED);
        let top = red.iter().map(|p| p[1]).fold(0.0, f32::max);
        assert!(top > 0.5 * 18.0, "no flag above the helipad: {top}");
    }

    #[test]
    fn the_ladder_leans_on_the_tank() {
        let size = [2.0, 6.0, 2.0];
        let ladder = corners(Kind::WaterTank, size, TANK_ROOF);
        let tank = corners(Kind::WaterTank, size, TANK);
        let reach = |points: &[[f32; 3]]| points.iter().map(|p| p[2]).fold(0.0, f32::max);
        let head = ladder.iter().filter(|p| (3.0..5.0).contains(&p[1]));
        let head: Vec<[f32; 3]> = head.copied().collect();
        assert!(!head.is_empty(), "no ladder");
        let near = head.iter().map(|p| p[2]).fold(f32::MAX, f32::min);
        assert!(near <= reach(&tank), "the ladder stands off the tank");
    }

    #[test]
    fn the_tank_stands_on_its_legs() {
        let tank = corners(Kind::WaterTank, [2.0, 6.0, 2.0], TANK);
        assert!(!tank.is_empty());
        assert!(
            tank.iter().all(|p| p[1] > 3.5),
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
