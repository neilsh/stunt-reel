//! The canal recipe (#2330): a cut channel along `z` between two grass shelves, and the same
//! cut under a road crossing.
//!
//! Every value is chosen by eye from the prop's box shape; nothing is read from the game
//! faces. One cross-section serves all three kinds, so neighbouring canal pieces meet: a
//! narrow water slot between stone-coped quay walls, a level apron a third of the way up
//! each side (films drive along it), a battered earth bank above it, and a grass shelf with
//! a darker chamfered verge (a gravel towpath on the `-x` side). The crossing adds a haunched deck along `x` on splayed legs, with open railings over the
//! water. The pool crossing flares the same section into a wider pool towards its `-z` end.
//!
//! Piece order for the budget (`try_add` drops later pieces first): banks, water and shelves,
//! then the deck and legs, the coping, the railings, the lane dashes and the mooring
//! piles.

use serde::Deserialize;

use crate::parts::cable::strut;
use crate::parts::mark::{On, mark, rect};
use crate::parts::post::post;
use crate::parts::railing::{Railing, railing};
use crate::prelude::*;
use crate::solid::SideShading;

/// The canal recipe.
#[derive(Clone, Copy, Debug)]
pub struct Canal;

/// Which canal piece a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// The open channel.
    Cut,
    /// The channel under a road on two pairs of splayed legs.
    Crossing,
    /// A crossing whose water widens into a pool towards `-z`.
    PoolCrossing,
}

/// What a canal row says.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which canal piece it is.
    pub kind: Kind,
}

/// Earth bank above the apron, browner than `swatch::DIRT`, the towpath's pale earth.
const EARTH: Colour = Colour::rgb(156, 118, 84);
/// The quay walls and the apron on them.
const APRON: Colour = swatch::CONCRETE;
/// The coping along the quay's edge.
const STONE: Colour = swatch::ROCK;
/// The verge, the approved sample's darker grass: no `swatch::GRASS.darker` share gives it.
const VERGE_GRASS: Colour = Colour::rgb(46, 92, 44);

/// The section at one `z` station, as `x` shares of the `-x` bank (`+x` mirrors it).
#[derive(Clone, Copy, Debug)]
struct Section {
    /// The quay wall on the water.
    quay: f32,
    /// Where the apron ends and the earth bank starts up.
    foot: f32,
}

/// The channel as neighbouring pieces meet it.
const NARROW: Section = Section {
    quay: 0.42,
    foot: 0.25,
};
/// The widened pool.
const POOL: Section = Section {
    quay: 0.27,
    foot: 0.22,
};

/// The `z` stations of a straight channel.
const STRAIGHT: [(f32, Section); 2] = [(0.0, NARROW), (1.0, NARROW)];
/// The `z` stations of the pool: wide at `-z`, flaring in under the road.
const FLARED: [(f32, Section); 4] = [(0.0, POOL), (0.2, POOL), (0.65, NARROW), (1.0, NARROW)];

/// The water's surface and the apron, height shares.
const WATER_TOP: f32 = 0.20;
const APRON_TOP: f32 = 0.34;
/// The coping's height above the apron, a height share.
const COPING: f32 = 0.018;
/// The underside of the grass shelves, a height share.
const GRASS_BASE: f32 = 0.93;
/// `x` shares: the bank's top edge and the verge chamfer's foot, the chamfer's top, the
/// verge's outer edge and the towpath.
const SHELF: f32 = 0.18;
const LIP: f32 = 0.161;
const VERGE: f32 = 0.12;
const PATH: [f32; 2] = [0.045, 0.085];

/// The gap between neighbouring solids, metres: they may share no edge in a closed mesh, and
/// solids set inside one another would flicker on the box's ends.
const HAIR: f32 = 2e-4;
/// How far the towpath and the verge lie below the grass beside them, a height share.
const SINK: f32 = 0.004;

/// The warm lamp on a leg, as the other recipes light theirs.
const LAMP_INDEX: u8 = 218;

/// The road's `z` shares in a box [`ROAD_BOX`] long.
const ROAD_Z: [f32; 2] = [0.40, 0.60];
/// The box length the road's shares are set for, metres: a longer box keeps that road.
const ROAD_BOX: f32 = 16.0;
/// The top of the deck and of the road on it, height shares.
const DECK_TOP: f32 = 0.935;
const ROAD_TOP: f32 = 0.945;

/// The box as metres from shares: `u` across `x`, `v` up, `s` along `z`.
#[derive(Clone, Copy)]
struct Shares {
    w: f32,
    h: f32,
    l: f32,
}

impl Shares {
    /// [`HAIR`] as a width share and as a height share.
    fn hair(&self) -> [f32; 2] {
        [HAIR / self.w, HAIR / self.h]
    }

    fn at(&self, u: f32, v: f32, s: f32) -> [f32; 3] {
        [(u - 0.5) * self.w, v * self.h, (s - 0.5) * self.l]
    }

    /// The `z` share of a road piece set at `s` in a [`ROAD_BOX`] box, the same metres from
    /// the middle in a longer one.
    fn road(&self, s: f32) -> f32 {
        0.5 + (s - 0.5) * (ROAD_BOX / self.l).min(1.0)
    }
}

/// A closed solid through `ring(section)` at each station, mirrored across `x` when asked.
fn swept(
    b: Shares,
    stations: &[(f32, Section)],
    mirror: bool,
    colour: Colour,
    ring: impl Fn(Section) -> Vec<[f32; 2]>,
) -> Model {
    let rings: Vec<Vec<[f32; 3]>> = stations
        .iter()
        .map(|&(s, section)| {
            ring(section)
                .into_iter()
                .map(|[u, v]| b.at(if mirror { 1.0 - u } else { u }, v, s))
                .collect()
        })
        .collect();
    let mut model = Model::new();
    if let Ok(solid) = Solid::loft(&rings, Caps::Both, SideShading::Faceted) {
        model.add(solid, colour, Look::Flat);
    }
    model
}

/// The quays with their aprons, and the earth banks above them.
fn banks(b: Shares, stations: &[(f32, Section)]) -> Model {
    let mut model = Model::new();
    for mirror in [false, true] {
        model.push(swept(b, stations, mirror, APRON, |c| {
            vec![
                [0.0, 0.0],
                [c.quay, 0.0],
                [c.quay, APRON_TOP],
                [0.0, APRON_TOP],
            ]
        }));
        model.push(swept(b, stations, mirror, EARTH, |c| {
            let v = APRON_TOP + b.hair()[1];
            vec![
                [0.0, v],
                [c.foot, v],
                [SHELF, GRASS_BASE],
                [0.0, GRASS_BASE],
            ]
        }));
    }
    // Only here: the deck and the legs share the apron's grey.
    model.ground(GroundKind::Tarmac, |c| c == APRON.0);
    model
}

/// The water, filling the slot between the quays.
fn water(b: Shares, stations: &[(f32, Section)]) -> Model {
    swept(b, stations, false, swatch::WATER, |c| {
        let quay = c.quay + b.hair()[0];
        vec![
            [quay, 0.0],
            [1.0 - quay, 0.0],
            [1.0 - quay, WATER_TOP],
            [quay, WATER_TOP],
        ]
    })
}

/// The grass shelves, verges and towpath over each `z` span.
fn shelves(b: Shares, spans: &[[f32; 2]]) -> Model {
    let mut model = Model::new();
    for &[s0, s1] in spans {
        let stations = [(s0, NARROW), (s1, NARROW)];
        // The towpath and the verge lie a little below the grass beside them. Every strip
        // stands a hair over the bank, a sunk one two, so no two share an edge.
        let mut strip = |mirror: bool, colour: Colour, x: [f32; 2], lip: f32, sunk: bool| {
            let (hairs, drop) = if sunk { (2.0, SINK) } else { (1.0, 0.0) };
            let (base, top) = (GRASS_BASE + hairs * b.hair()[1], 1.0 - drop);
            model.push(swept(b, &stations, mirror, colour, |_| {
                vec![[x[0], base], [x[1], base], [lip, top], [x[0], top]]
            }));
        };
        strip(false, swatch::GRASS, [0.0, PATH[0]], PATH[0], false);
        strip(false, swatch::DIRT, PATH, PATH[1], true);
        strip(false, swatch::GRASS, [PATH[1], VERGE], VERGE, false);
        strip(false, VERGE_GRASS, [VERGE, SHELF], LIP, true);
        strip(true, swatch::GRASS, [0.0, VERGE], VERGE, false);
        strip(true, VERGE_GRASS, [VERGE, SHELF], LIP, true);
    }
    model
}

/// The stone coping along each quay's edge.
fn coping(b: Shares, stations: &[(f32, Section)]) -> Model {
    let mut model = Model::new();
    for mirror in [false, true] {
        model.push(swept(b, stations, mirror, STONE, |c| {
            let (base, top) = (APRON_TOP + b.hair()[1], APRON_TOP + COPING);
            vec![
                [c.quay - 0.018, base],
                [c.quay + 0.006, base],
                [c.quay + 0.006, top],
                [c.quay - 0.012, top],
            ]
        }));
    }
    model
}

/// The deck: a slab laid on the shelves, haunched down over the water, with the road on it.
fn deck(b: Shares) -> Model {
    let [s0, s1] = ROAD_Z.map(|s| b.road(s));
    let mut model = Model::new();
    let outline = [
        [0.0, GRASS_BASE],
        [SHELF, GRASS_BASE],
        [0.30, 0.85],
        [0.70, 0.85],
        [1.0 - SHELF, GRASS_BASE],
        [1.0, GRASS_BASE],
        [1.0, DECK_TOP],
        [0.0, DECK_TOP],
    ]
    .map(|[u, v]| {
        let [x, y, _] = b.at(u, v, 0.0);
        [x, y]
    });
    let span = (s0 - 0.5) * b.l..(s1 - 0.5) * b.l;
    if let Ok(profile) = Profile::poly(&outline)
        && let Ok(solid) = Solid::extrude(&profile, Axis::Z, span, Caps::Both)
    {
        model.add(solid, swatch::CONCRETE, Look::Flat);
    }
    let [a0, a1] = [ROAD_Z[0] + 0.012, ROAD_Z[1] - 0.012].map(|s| b.road(s));
    if let Ok(top) = Box3::try_new(b.at(0.0, DECK_TOP, a0), b.at(1.0, ROAD_TOP, a1)) {
        model.add(Solid::box_(top), swatch::ROAD, Look::Flat);
    }
    model
}

/// Two pairs of legs standing in the bed and splaying up to the deck, a lamp on each.
fn legs(b: Shares) -> Model {
    let mut model = Model::new();
    for set in [0.43, 0.57] {
        let s = b.road(set);
        for (foot, top) in [(0.455, 0.36), (0.545, 0.64)] {
            // On the outer face of the leg, two thirds of the way up.
            let lamp_u = foot + (top - foot) * 0.66;
            let lamp_s = b.road(set + (set - 0.5) * 0.14);
            model.lamp(b.at(lamp_u, 0.57, lamp_s), LAMP_INDEX);
            model.push(strut(
                b.at(foot, 0.02, s),
                b.at(top, 0.86, s),
                0.006 * b.w,
                swatch::CONCRETE,
            ));
        }
    }
    model
}

/// An open rail along each side of the deck over the channel.
fn rails(b: Shares) -> Model {
    let mut model = Model::new();
    for s in [ROAD_Z[0] + 0.008, ROAD_Z[1] - 0.008].map(|s| b.road(s)) {
        let (from, to) = (b.at(0.17, ROAD_TOP, s), b.at(0.83, ROAD_TOP, s));
        let height = (1.0 - ROAD_TOP) * b.h;
        let spec = Railing {
            // A hair over a third of the run, so it rounds to three gaps.
            post_spacing: (to[0] - from[0]) * 0.34,
            rails: 1,
            post_half: 0.003 * b.w,
            rail_half: 0.002 * b.w,
            ..Railing::new(height)
        };
        model.push(railing(Path::new(&[from, to]), spec, swatch::WHITE));
    }
    model
}

/// Lane dashes painted along the road.
fn dashes(b: Shares, budget: &mut Budget, m: &mut Model) {
    let Ok(bounds) = Box3::from_size([b.w, b.h, b.l]) else {
        return;
    };
    let along = [b.road(0.496), b.road(0.504)];
    for u in [0.09, 0.36, 0.64, 0.91] {
        let ring = rect([u - 0.05, u + 0.05], along);
        mark(bounds, On::Top(ROAD_TOP), 0.001, &ring, swatch::ROAD_DASH).lay(m, budget);
    }
}

/// The quay's `x` share at `z` share `s`, between the stations either side of it.
fn quay_at(stations: &[(f32, Section)], s: f32) -> f32 {
    for pair in stations.windows(2) {
        if let [(s0, a), (s1, b)] = pair
            && s <= *s1
        {
            let t = if s1 > s0 {
                ((s - s0) / (s1 - s0)).clamp(0.0, 1.0)
            } else {
                0.0
            };
            return a.quay + (b.quay - a.quay) * t;
        }
    }
    NARROW.quay
}

/// Timber mooring piles standing in the water against both quays at `z` shares `at`.
fn piles(b: Shares, stations: &[(f32, Section)], at: &[f32]) -> Model {
    let mut model = Model::new();
    for &s in at {
        let u = quay_at(stations, s) + 0.014;
        for u in [u, 1.0 - u] {
            model.push(post(
                b.at(u, 0.0, s),
                (APRON_TOP + 0.05) * b.h,
                0.006 * b.w,
                swatch::DARK_WOOD,
            ));
        }
    }
    model
}

impl Recipe for Canal {
    const NAME: &'static str = "canal";
    const FLOOR: u32 = 200;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let Ok(bounds) = site.box3() else {
            return;
        };
        let [w, h, l] = bounds.size();
        let b = Shares { w, h, l };
        let mut budget = site.budget();
        let crossing = p.kind != Kind::Cut;
        let stations: &[(f32, Section)] = match p.kind {
            Kind::Cut | Kind::Crossing => &STRAIGHT,
            Kind::PoolCrossing => &FLARED,
        };
        // Under the road the deck takes the shelves' place.
        let [r0, r1] = ROAD_Z.map(|s| b.road(s));
        let open = [[0.0, r0], [r1, 1.0]];
        let spans: &[[f32; 2]] = if crossing { &open } else { &[[0.0, 1.0]] };
        m.try_add(&mut budget, banks(b, stations));
        m.try_add(&mut budget, water(b, stations));
        m.try_add(&mut budget, shelves(b, spans));
        // The dashes are painted on the deck's road, so go only with it.
        let mut road = false;
        if crossing {
            road = m.try_add(&mut budget, deck(b));
            m.try_add(&mut budget, legs(b));
        }
        m.try_add(&mut budget, coping(b, stations));
        if crossing {
            m.try_add(&mut budget, rails(b));
            if road {
                dashes(b, &mut budget, m);
            }
            m.try_add(&mut budget, piles(b, stations, &[1.0 / 6.0, 5.0 / 6.0]));
        } else {
            m.try_add(
                &mut budget,
                piles(b, stations, &[1.0 / 6.0, 0.5, 5.0 / 6.0]),
            );
        }
        m.ground_swatches()
            .ground(GroundKind::Grass, |c| c == VERGE_GRASS.0)
            .ground(GroundKind::Sand, |c| c == EARTH.0)
            .ground(GroundKind::Water, |c| c == swatch::WATER.0);
    }

    fn check(p: &Params) -> Result<(), RecipeError> {
        match p.kind {
            Kind::Cut | Kind::Crossing | Kind::PoolCrossing => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{CheckOpts, check_recipe, recipe_case};
    use stunt_core::world::OpenModelMesh;

    /// The box of the short rows.
    const BOX: [f32; 3] = [40.0, 9.0, 16.0];
    /// The box of 0x034C and 0x034D, long in `z`.
    const LONG: [f32; 3] = [40.0, 9.0, 80.0];

    #[test]
    fn canal_fills_its_box_within_its_budget() {
        let cases = [
            recipe_case("cut-0574", r#"{ kind = "cut" }"#),
            recipe_case("crossing-0573", r#"{ kind = "crossing" }"#),
            recipe_case("pool-036D", r#"{ kind = "pool_crossing" }"#),
            recipe_case("cut-0575", r#"{ kind = "cut" }"#),
            recipe_case("crossing-034D", r#"{ kind = "crossing" }"#),
            recipe_case("cut-0216", r#"{ kind = "cut" }"#),
            recipe_case("cut-0218", r#"{ kind = "cut" }"#),
            recipe_case("cut-034C", r#"{ kind = "cut" }"#),
        ];
        check_recipe::<Canal>(
            &cases,
            &[
                (24, 66),
                (54, 33),
                (66, 1),
                (24, 70),
                (66, 0),
                (14, 0),
                (19, 0),
                (20, 0),
            ],
            CheckOpts {
                fit: Canal::FIT,
                closed_solids: true,
                allow_empty: false,
            },
        );
    }

    /// The mesh of `kind` at `size` with `budget`, unstretched.
    fn mesh(kind: Kind, size: [f32; 3], budget: u32) -> OpenModelMesh {
        let site = Site {
            size,
            seed: 0,
            budget,
        };
        let mut m = Model::new();
        Canal::build(&Params { kind }, &site, &mut m);
        m.finish_with(size, FitMode::Exact)
    }

    /// Every corner painted `colour`, as shares of the box.
    fn corners(mesh: &OpenModelMesh, colour: Colour, size: [f32; 3]) -> Vec<[f32; 3]> {
        mesh.triangles
            .iter()
            .zip(&mesh.corner_colours)
            .filter(|(_, colours)| colours.contains(&colour.0))
            .flat_map(|((corners, _), _)| corners)
            .map(|p| [p[0] / size[0] + 0.5, p[1] / size[1], p[2] / size[2] + 0.5])
            .collect()
    }

    /// The least and greatest of `axis` over `points`.
    fn extent(points: &[[f32; 3]], axis: usize) -> (f32, f32) {
        points.iter().fold((f32::MAX, f32::MIN), |(lo, hi), p| {
            (lo.min(p[axis]), hi.max(p[axis]))
        })
    }

    #[test]
    fn the_rows_draw_every_piece_at_their_budgets() {
        // The cut's budget is ten times the game's 24 triangles; its last piece, the piles,
        // still fits. The crossings' last pieces fit too.
        for (kind, size, tris, near, full) in [
            (Kind::Cut, BOX, 24, 66, 228),
            (Kind::Crossing, BOX, 54, 33, 492),
            (Kind::PoolCrossing, BOX, 66, 1, 604),
            (Kind::Cut, BOX, 24, 70, 228),
            (Kind::Crossing, LONG, 66, 0, 492),
        ] {
            let built = mesh(kind, size, budget(tris, near));
            assert_eq!(built.triangles.len(), full, "{kind:?}");
        }
    }

    #[test]
    fn the_channel_runs_along_z_in_a_bed_below_the_grass() {
        for size in [BOX, LONG] {
            for kind in [Kind::Cut, Kind::Crossing] {
                let built = mesh(kind, size, 2000);
                let water = corners(&built, swatch::WATER, size);
                let (z0, z1) = extent(&water, 2);
                assert!(z0 < 0.001 && z1 > 0.999, "water spans z {z0}..{z1}");
                let (x0, x1) = extent(&water, 0);
                assert!(x0 > 0.35 && x1 < 0.65, "water spans x {x0}..{x1}");
                let top = extent(&water, 1).1;
                let grass = extent(&corners(&built, swatch::GRASS, size), 1);
                assert!(top <= 0.21 && grass.0 > 0.9, "water {top}, grass {grass:?}");
            }
        }
    }

    #[test]
    fn both_sides_have_a_level_apron_for_vehicles() {
        let built = mesh(Kind::Cut, BOX, budget(24, 66));
        let apron = corners(&built, APRON, BOX);
        let top: Vec<[f32; 3]> = apron
            .into_iter()
            .filter(|p| (p[1] - APRON_TOP).abs() < 0.001)
            .collect();
        for (from, to) in [(0.25, 0.42), (0.58, 0.75)] {
            // The apron's top reaches from under the bank to the quay edge.
            assert!(
                top.iter().any(|p| p[0] <= from) && top.iter().any(|p| p[0] >= to - 0.001),
                "no apron over x {from}..{to}"
            );
        }
        let earth = corners(&built, EARTH, BOX);
        assert!(
            earth.iter().all(|p| p[0] <= 0.2501 || p[0] >= 0.7499),
            "the bank stands on the apron"
        );
    }

    /// The `points` at `z` share `z`.
    fn station(points: &[[f32; 3]], z: f32) -> Vec<[f32; 3]> {
        let here = |p: &[f32; 3]| (p[2] - z).abs() < 0.001;
        points.iter().copied().filter(here).collect()
    }

    #[test]
    fn the_pool_water_stays_inside_the_bed() {
        let built = mesh(Kind::PoolCrossing, BOX, 2000);
        let [water, quays, earth] =
            [swatch::WATER, APRON, EARTH].map(|colour| corners(&built, colour, BOX));
        assert!(extent(&water, 1).1 < APRON_TOP, "water tops the apron");
        // Both ends and both bends of the flare.
        for (z, _) in FLARED {
            let (x0, x1) = extent(&station(&water, z), 0);
            // How far in from each side `points` reach.
            let reach = |points: &[[f32; 3]]| {
                let xs: Vec<f32> = station(points, z).iter().map(|p| p[0]).collect();
                (
                    xs.iter().copied().filter(|&x| x < 0.5).fold(0.0, f32::max),
                    xs.iter().copied().filter(|&x| x > 0.5).fold(1.0, f32::min),
                )
            };
            let (quay, bank) = (reach(&quays), reach(&earth));
            assert!(x0 < x1, "no water at z {z}");
            assert!(
                x0 >= quay.0 && x1 <= quay.1,
                "water {x0}..{x1} past the quays {quay:?} at z {z}"
            );
            assert!(
                x0 > bank.0 && x1 < bank.1,
                "water {x0}..{x1} under the banks {bank:?} at z {z}"
            );
        }
    }

    #[test]
    fn the_pool_widens_towards_minus_z_and_meets_the_cut_at_plus_z() {
        let built = mesh(Kind::PoolCrossing, BOX, 2000);
        let water = corners(&built, swatch::WATER, BOX);
        let at = |z: f32| extent(&station(&water, z), 0);
        let (wide, narrow) = (at(0.0), at(1.0));
        assert!(wide.0 < 0.30 && wide.1 > 0.70, "pool end {wide:?}");
        let cut = extent(&corners(&mesh(Kind::Cut, BOX, 2000), swatch::WATER, BOX), 0);
        assert!(
            (narrow.0 - cut.0).abs() < 1e-4 && (narrow.1 - cut.1).abs() < 1e-4,
            "far end {narrow:?}, cut {cut:?}"
        );
    }

    #[test]
    fn a_longer_box_keeps_the_road_in_metres() {
        let width = |size: [f32; 3]| {
            let built = mesh(Kind::Crossing, size, 2000);
            [swatch::ROAD, swatch::CONCRETE].map(|colour| {
                // The deck and its road: the corners at the road's height.
                let top: Vec<[f32; 3]> = corners(&built, colour, size)
                    .into_iter()
                    .filter(|p| (p[1] - DECK_TOP).abs() < 0.001)
                    .collect();
                let (z0, z1) = extent(&top, 2);
                (z1 - z0) * size[2]
            })
        };
        let (short, long) = (width(BOX), width(LONG));
        for (a, b) in short.into_iter().zip(long) {
            assert!(a > 2.0 && (a - b).abs() < 1e-3, "road {a} m, long {b} m");
        }
    }

    /// The crossing's road is the grey of the roads it joins (#3723).
    #[test]
    fn the_crossings_road_is_road_grey_tarmac() {
        for kind in [Kind::Crossing, Kind::PoolCrossing] {
            let built = mesh(kind, BOX, 2000);
            let slots: Vec<GroundKind> = built.materials.slots().map(|m| m.ground).collect();
            let road = (0..built.triangles.len()).any(|i| {
                slots[usize::from(built.material_slot(i))] == GroundKind::Tarmac
                    && built.corner_colours[i] == [swatch::ROAD.0; 3]
            });
            assert!(road, "{kind:?} has no road tarmac");
        }
    }

    /// Neighbouring pieces and the road meet on the box's ends, so they are exact.
    #[test]
    fn the_channel_and_the_road_reach_the_box_ends_to_a_millimetre() {
        for size in [BOX, LONG] {
            for kind in [Kind::Cut, Kind::Crossing, Kind::PoolCrossing] {
                let built = mesh(kind, size, 2000);
                let water = corners(&built, swatch::WATER, size);
                let (z0, z1) = extent(&water, 2);
                assert!(z0.abs() * size[2] < 1e-3 && (z1 - 1.0).abs() * size[2] < 1e-3);
                if kind == Kind::Cut {
                    continue;
                }
                let road = corners(&built, swatch::ROAD, size);
                let (x0, x1) = extent(&road, 0);
                assert!(x0.abs() * size[0] < 1e-3 && (x1 - 1.0).abs() * size[0] < 1e-3);
            }
        }
    }

    #[test]
    fn the_road_spans_the_box_across_the_water() {
        for kind in [Kind::Crossing, Kind::PoolCrossing] {
            let built = mesh(kind, BOX, 2000);
            let road = corners(&built, swatch::ROAD, BOX);
            let (x0, x1) = extent(&road, 0);
            assert!(x0 < 0.001 && x1 > 0.999, "road spans x {x0}..{x1}");
            let (z0, z1) = extent(&road, 2);
            assert!(z0 > 0.39 && z1 < 0.61, "road spans z {z0}..{z1}");
            assert!(extent(&road, 1).0 > 0.9, "road is above the water");
        }
    }

    /// Each painted mark a row shows is there at its own budget.
    #[test]
    fn the_rows_lose_no_mark_to_their_budgets() {
        for (row, size, budget) in [
            (r#"{ kind = "crossing" }"#, [40.0, 9.0, 80.0], 660),
            (r#"{ kind = "pool_crossing" }"#, [40.0, 9.0, 16.0], 660),
            (r#"{ kind = "crossing" }"#, [40.0, 9.0, 16.0], 540),
        ] {
            let drawn = |budget| {
                crate::testing::row_mesh::<Canal>(row, size, 0, budget)
                    .triangles
                    .len()
            };
            assert_eq!(
                drawn(budget),
                drawn(100_000),
                "{row} in {size:?} at {budget}"
            );
        }
    }
}
