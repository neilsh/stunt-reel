//! Designs for the facade kinds (#2565).

use super::{
    ASPHALT, Awning, Axis, BLUE, Bands, BuildingParams, DARK_BLUE, DARK_RED, DARK_WOOD, DIRT,
    Frame, GOLD, GREEN, ORANGE, RED, ROAD, ROCK, Rng, Roof, SAND, Site, Streams, Symbol, WHITE,
    WOOD, grid, mass, params, pick, snap, storeys,
};
use crate::colour::Colour;
use crate::parts::wall::{Plan, TaperSide};

/// A shopfront: a false front before a low body, two units, or one striped wall.
pub(super) fn shopfront(f: Frame, site: &Site, r: &mut Streams) -> BuildingParams {
    let (wall, roof) = pick(
        &mut r.tone,
        &[
            (DIRT, DARK_RED),
            (WOOD, ASPHALT),
            (SAND, ROAD),
            (RED, ROAD),
            (BLUE, ASPHALT),
            (WHITE, DARK_BLUE),
        ],
    );
    let wall = wall.darker(r.tone.range(0.0, 0.08));
    let windows = pick(&mut r.tone, &[ASPHALT, DARK_BLUE, ROAD]);
    let awnings = [
        vec![RED, WHITE],
        vec![GREEN, WHITE],
        vec![DARK_BLUE, WHITE],
        vec![ORANGE, WHITE],
        vec![GOLD],
    ];
    let h = site.size[1];
    let mut masses = Vec::new();
    let mut fronts = 1;
    match pick(&mut r.plan, &[0, 1, 2]) {
        // A false front before a lower roofed body.
        0 => {
            let depth = grid(&mut r.plan, 0.1, 0.15);
            let body_h = grid(&mut r.plan, 0.65, 0.8);
            let mut front = mass(f, [0.0, 0.0, 1.0, depth], 1.0);
            front.storeys = Some(storeys(h));
            let mut body = mass(f, [0.0, depth, 1.0, 1.0], body_h);
            body.roof = pick(&mut r.roof, &[Roof::Gable, Roof::Shed]);
            body.ridge = Some(f.ridge(true));
            body.low = Some(f.back());
            body.storeys = Some(storeys(h * body_h));
            masses.push(front);
            masses.push(body);
        }
        // Two units side by side, of different heights.
        1 => {
            let cut = grid(&mut r.plan, 0.4, 0.6);
            let low = grid(&mut r.plan, 0.7, 0.9);
            let (a, b) = if r.plan.chance(0.5) {
                (1.0, low)
            } else {
                (low, 1.0)
            };
            fronts = 2;
            for (lo, hi, height) in [(0.0, cut, a), (cut, 1.0, b)] {
                let mut unit = mass(f, [lo, 0.0, hi, 1.0], height);
                unit.storeys = Some(storeys(h * height));
                masses.push(unit);
            }
        }
        // One striped wall.
        _ => {
            let striped_h = grid(&mut r.plan, 0.7, 0.95);
            let mut striped = mass(f, [0.0, 0.0, 1.0, 1.0], striped_h);
            striped.bands = Some(Bands {
                colours: vec![wall, pick(&mut r.tone, &[WHITE, GOLD, DARK_RED, DARK_BLUE])],
                n: pick(&mut r.plan, &[5, 7]),
                across: Axis::X,
                check: false,
                rows: 0,
            });
            striped.storeys = Some(0);
            masses.push(striped);
        }
    }
    let symbol = pick(&mut r.sign, &[Symbol::Cart, Symbol::Cart, Symbol::Cup]);
    for m in masses.iter_mut().take(fronts) {
        m.door = Some(wall.darker(0.5));
        m.door_at = Some([0.35, 0.65, 0.6]);
        m.awning = Some(Awning {
            colours: pick(&mut r.tone, &awnings),
            stripes: 6,
            depth: 0.2,
            at: 0.55,
        });
        m.sign = Some(pick(&mut r.sign, &[WHITE, GOLD, DARK_RED, DARK_BLUE]));
        m.symbol = Some(symbol);
        m.sign_at = Some([0.2, 0.7, 0.8, 0.9]);
    }
    let mut p = params(wall, roof, Some(windows), masses);
    p.storeys = storeys(h * 0.8);
    p
}

/// A cafe: a low building behind a patio of umbrellas, an open canopy, or a wide awning.
pub(super) fn cafe(f: Frame, site: &Site, r: &mut Streams) -> BuildingParams {
    let (wall, roof) = pick(
        &mut r.tone,
        &[
            (SAND, DARK_RED),
            (WHITE, ROAD),
            (WOOD, ASPHALT),
            (DIRT, DARK_WOOD),
            (ROCK, DARK_BLUE),
            (SAND, GREEN),
        ],
    );
    let wall = wall.darker(r.tone.range(0.0, 0.08));
    let windows = pick(&mut r.tone, &[ASPHALT, DARK_BLUE]);
    let awnings = [
        vec![RED, WHITE],
        vec![GREEN, WHITE],
        vec![DARK_BLUE, WHITE],
        vec![ORANGE, WHITE],
        vec![GOLD],
    ];
    let patios = [GREEN, SAND, ROAD];
    let umbrellas = [RED, BLUE, GREEN, GOLD, ORANGE];
    let h = site.size[1];
    let mut masses = Vec::new();
    match pick(&mut r.plan, &[0, 1, 2]) {
        // A low building behind a patio of umbrellas.
        0 => {
            let depth = grid(&mut r.plan, 0.4, 0.6);
            let back = 1.0 - depth;
            let building_h = grid(&mut r.plan, 0.4, 0.5);
            let mut building = mass(f, [0.0, back, 1.0, 1.0], building_h);
            building.roof = pick(&mut r.roof, &[Roof::Flat, Roof::Gable, Roof::Hip]);
            building.ridge = Some(f.ridge(true));
            building.storeys = Some(storeys(h * building_h));
            building.door = Some(wall.darker(0.5));
            building.door_at = Some([0.4, 0.6, 0.55]);
            building.sign = Some(pick(&mut r.sign, &[WHITE, GOLD, DARK_RED, DARK_BLUE]));
            building.symbol = Some(Symbol::Cup);
            building.sign_at = Some([0.25, 0.6, 0.75, 0.8]);
            masses.push(building);
            let patio_colour = pick(&mut r.tone, &patios);
            let mut patio = mass(f, [0.0, 0.0, 1.0, back], 0.05);
            patio.wall = Some(patio_colour);
            patio.roof_colour = Some(patio_colour);
            patio.storeys = Some(0);
            masses.push(patio);
            let n = pick(&mut r.plan, &[1u8, 2, 3]);
            let uw = grid(&mut r.plan, 0.1, 0.15);
            let uh = grid(&mut r.plan, 0.2, 0.3);
            for k in 0..n {
                let slot = (f32::from(k) + 0.5) / f32::from(n);
                let u0 = snap(slot - uw / 2.0, 0.0, 1.0 - uw);
                let v0 = snap((back - uw) / 2.0, 0.0, back - uw);
                let colour = pick(&mut r.tone, &umbrellas);
                let mut umbrella = mass(f, [u0, v0, u0 + uw, v0 + uw], uh);
                umbrella.y0 = 0.05;
                umbrella.plan = Plan::Octagon;
                umbrella.roof = Roof::Cone;
                umbrella.pitch = Some(0.9);
                umbrella.wall = Some(colour);
                umbrella.roof_colour = Some(colour);
                umbrella.storeys = Some(0);
                masses.push(umbrella);
            }
        }
        // An open canopy over a low counter.
        1 => {
            let counter_depth = grid(&mut r.plan, 0.4, 0.6);
            let mut counter = mass(f, [0.0, 0.0, 1.0, counter_depth], 0.3);
            counter.storeys = Some(0);
            counter.door = Some(wall.darker(0.5));
            counter.door_at = Some([0.35, 0.65, 0.5]);
            counter.sign = Some(pick(&mut r.sign, &[WHITE, GOLD, DARK_RED]));
            counter.symbol = Some(Symbol::Cup);
            counter.sign_at = Some([0.05, 0.62, 0.95, 0.9]);
            let mut canopy = mass(f, [0.0, 0.0, 1.0, 1.0], 0.4);
            canopy.y0 = 0.6;
            canopy.roof = Roof::Hip;
            canopy.pitch = Some(0.4);
            canopy.roof_colour = Some(pick(&mut r.roof, &[RED, BLUE, DARK_RED]));
            canopy.storeys = Some(0);
            masses.push(counter);
            masses.push(canopy);
        }
        // A low block with a wide awning.
        _ => {
            let block_h = grid(&mut r.plan, 0.45, 0.65);
            let mut block = mass(f, [0.0, 0.0, 1.0, 1.0], block_h);
            block.roof = Roof::Flat;
            block.storeys = Some(storeys(h * block_h));
            block.door = Some(wall.darker(0.5));
            block.awning = Some(Awning {
                colours: pick(&mut r.tone, &awnings),
                stripes: 6,
                depth: 0.35,
                at: 0.5,
            });
            block.sign = Some(pick(&mut r.sign, &[WHITE, GOLD, DARK_RED, DARK_BLUE]));
            block.symbol = Some(Symbol::Cup);
            block.sign_at = Some([0.25, 0.7, 0.75, 0.9]);
            masses.push(block);
        }
    }
    let mut p = params(wall, roof, Some(windows), masses);
    p.storeys = storeys(h * 0.4);
    p
}

/// A castle: a centred keep with back towers, a back keep with gate towers, or a corner keep.
pub(super) fn castle(f: Frame, site: &Site, r: &mut Streams) -> BuildingParams {
    let (wall, roof) = pick(
        &mut r.tone,
        &[
            (ROCK, ROAD),
            (ROAD, ASPHALT),
            (SAND, DIRT),
            (DIRT, DARK_WOOD),
            (ROCK, DARK_BLUE),
            (SAND, ROAD),
        ],
    );
    let wall = wall.darker(r.tone.range(0.0, 0.06));
    let windows = pick(&mut r.tone, &[ASPHALT, DARK_BLUE]);
    let h = site.size[1];
    // A low ward and 0.5-high towers keep every tower below the keep, so a feature stands on
    // the keep rather than on a tower with no room in front of it.
    let base_h = 0.4;
    let tower_h = 0.5;
    let mut masses = Vec::new();
    let mut base = mass(f, [0.0, 0.0, 1.0, 1.0], base_h);
    base.crenel = true;
    base.storeys = if r.plan.chance(0.5) {
        Some(storeys(h * base_h))
    } else {
        Some(0)
    };
    base.door = Some(wall.darker(0.5));
    base.door_at = Some([0.4, 0.6, 0.6]);
    masses.push(base);
    let kw = grid(&mut r.plan, 0.3, 0.45);
    let kd = grid(&mut r.plan, 0.3, 0.45);
    let tw = grid(&mut r.plan, 0.15, 0.2);
    let (keep_uv, towers) = match pick(&mut r.plan, &[0, 1, 2]) {
        // A centred keep with towers at the back corners.
        0 => {
            let ku = snap((1.0 - kw) / 2.0, 0.0, 1.0 - kw);
            let kv = snap((1.0 - kd) / 2.0, 0.0, 1.0 - kd);
            (
                [ku, kv, ku + kw, kv + kd],
                vec![[0.0, 1.0 - tw, tw, 1.0], [1.0 - tw, 1.0 - tw, 1.0, 1.0]],
            )
        }
        // A keep at the back with towers flanking the front gate.
        1 => {
            let ku = snap((1.0 - kw) / 2.0, 0.0, 1.0 - kw);
            (
                [ku, 1.0 - kd, ku + kw, 1.0],
                vec![[0.0, 0.0, tw, tw], [1.0 - tw, 0.0, 1.0, tw]],
            )
        }
        // A keep in one corner with towers at the other three.
        _ => {
            let left = r.plan.chance(0.5);
            let front = r.plan.chance(0.5);
            let ku = if left { 0.0 } else { 1.0 - kw };
            let kv = if front { 0.0 } else { 1.0 - kd };
            let ou = if left { 1.0 - tw } else { 0.0 };
            let ov = if front { 1.0 - tw } else { 0.0 };
            let su = if left { 0.0 } else { 1.0 - tw };
            let sv = if front { 0.0 } else { 1.0 - tw };
            (
                [ku, kv, ku + kw, kv + kd],
                vec![
                    [ou, ov, ou + tw, ov + tw],
                    [su, ov, su + tw, ov + tw],
                    [ou, sv, ou + tw, sv + tw],
                ],
            )
        }
    };
    let mut keep = mass(f, keep_uv, 1.0 - base_h);
    keep.y0 = base_h;
    keep.roof = if r.roof.chance(0.4) {
        pick(&mut r.roof, &[Roof::Cone, Roof::Hip])
    } else {
        Roof::Flat
    };
    keep.crenel = keep.roof == Roof::Flat;
    keep.pitch = (keep.roof != Roof::Flat).then_some(0.45);
    keep.wall = Some(wall.darker(0.08));
    keep.windows = Some(ASPHALT);
    keep.storeys = Some(2);
    masses.push(keep);
    for uv in towers {
        let mut tower = mass(f, uv, tower_h);
        tower.y0 = base_h;
        tower.roof = Roof::Flat;
        tower.crenel = true;
        tower.wall = Some(wall.darker(0.2));
        tower.storeys = Some(0);
        masses.push(tower);
    }
    let mut p = params(wall, roof, Some(windows), masses);
    p.storeys = storeys(h * base_h);
    p
}

/// A soundstage: a tall plain box shed with a wide door and a lower stage house behind.
pub(super) fn soundstage(f: Frame, _site: &Site, r: &mut Streams) -> BuildingParams {
    let wall = pick(&mut r.tone, &[SAND, DIRT]);
    let roof = pick(&mut r.tone, &[ASPHALT, ROAD, DARK_RED]);
    let mut main = mass(f, [0.0, 0.0, 1.0, 1.0], 0.9);
    main.roof = pick(&mut r.roof, &[Roof::Flat, Roof::Barrel]);
    main.ridge = Some(f.ridge(true));
    main.storeys = Some(0);
    main.door = Some(wall.darker(0.6));
    main.door_at = Some([0.3, 0.1, 0.7]);
    let mut stage = mass(f, [0.0, 0.6, 1.0, 1.0], 0.6);
    stage.roof = Roof::Flat;
    stage.wall = Some(wall.darker(0.08));
    stage.storeys = Some(0);
    let mut p = params(wall, roof, None, vec![main, stage]);
    p.storeys = 0;
    p
}

/// A police station: two storeys in an L, leaving the front-left quadrant empty.
pub(super) fn police_station(f: Frame, site: &Site, r: &mut Streams) -> BuildingParams {
    let (wall, roof) = pick(
        &mut r.tone,
        &[
            (ROCK, ROAD),
            (ROAD, ASPHALT),
            (BLUE, ROAD),
            (DARK_BLUE, ASPHALT),
            (ROCK, DARK_BLUE),
            (BLUE, ASPHALT),
        ],
    );
    let wall = wall.darker(r.tone.range(0.0, 0.08));
    let windows = pick(&mut r.tone, &[ASPHALT, DARK_BLUE]);
    let levels = storeys(site.size[1]);
    let mut right = mass(f, [0.5, 0.0, 1.0, 1.0], 1.0);
    right.roof = Roof::Flat;
    right.storeys = Some(levels);
    right.door = Some(wall.darker(0.5));
    right.door_at = Some([0.35, 0.65, 0.6]);
    let mut back_left = mass(f, [0.0, 0.5, 0.5, 1.0], 1.0);
    back_left.roof = Roof::Flat;
    back_left.storeys = Some(levels);
    let mut p = params(wall, roof, Some(windows), vec![right, back_left]);
    p.storeys = levels;
    p
}

/// A factory: a low hall under a sawtooth roof, with a loading canopy along the front, or a low
/// block with a tapered wing at each end. The form comes from its own stream, so choosing it
/// leaves the tone, plan and roof draws untouched.
pub(super) fn factory(f: Frame, site: &Site, r: &mut Streams) -> BuildingParams {
    let (wall, roof) = pick(
        &mut r.tone,
        &[
            (SAND, ASPHALT),
            (WHITE, ROAD),
            (DIRT, DARK_RED),
            (DARK_RED, ASPHALT),
            (RED, ROAD),
            (SAND, ROAD),
        ],
    );
    let wall = wall.darker(r.tone.range(0.0, 0.05));
    let glass = BLUE;
    let mut form = Rng::new(site.seed, "form");
    if pick(&mut form, &[0, 1]) == 0 {
        return end_wings(f, wall, roof, glass, r);
    }
    // The hall is one low storey; the bays above it are the sawtooth's glazed faces and slopes.
    let base_h = grid(&mut r.plan, 0.3, 0.35);
    let bays = pick(&mut r.plan, &[4u8, 5, 6]);
    let pitch = grid(&mut r.roof, 0.2, 0.35);
    let mut base = mass(f, [0.0, 0.0, 1.0, 1.0], base_h);
    base.roof = Roof::Flat;
    base.storeys = Some(1);
    base.door = Some(wall.darker(0.5));
    base.door_at = Some([0.3, 0.7, 0.6]);
    let mut masses = vec![base];
    // One wedge a bay: its tall side is the glazed face and its slope falls to the front.
    for k in 0..bays {
        let v0 = snap(0.2 + 0.8 * f32::from(k) / f32::from(bays), 0.0, 1.0);
        let v1 = if k + 1 == bays {
            1.0
        } else {
            snap(0.2 + 0.8 * f32::from(k + 1) / f32::from(bays), 0.0, 1.0)
        };
        let mut bay = mass(f, [0.0, v0, 1.0, v1], 1.0 - base_h);
        bay.y0 = base_h;
        bay.roof = Roof::Shed;
        bay.pitch = Some(pitch);
        bay.low = Some(f.front);
        bay.wall = Some(glass);
        bay.storeys = Some(0);
        masses.push(bay);
    }
    let mut canopy = mass(f, [0.0, 0.0, 1.0, 0.2], 0.45);
    canopy.roof = Roof::Shed;
    canopy.pitch = Some(pitch);
    canopy.low = Some(f.front);
    canopy.wall = Some(wall.darker(0.1));
    canopy.storeys = Some(0);
    masses.push(canopy);
    params(wall, roof, Some(glass), masses)
}

/// The end-wing factory: a low central block with a narrower, flat-roofed tapered wing at each
/// end along the front axis (`u`), the low-end wing tapering its `x0` side and the high-end
/// wing its `x1` side, so the pair reads from the top whichever way the front runs.
fn end_wings(
    f: Frame,
    wall: Colour,
    roof: Colour,
    glass: Colour,
    r: &mut Streams,
) -> BuildingParams {
    let centre_h = grid(&mut r.plan, 0.55, 0.7);
    let wing_h = grid(&mut r.plan, 0.35, 0.5);
    let mut centre = mass(f, [0.3, 0.0, 0.7, 1.0], centre_h);
    centre.storeys = Some(1);
    centre.door = Some(wall.darker(0.5));
    centre.door_at = Some([0.3, 0.7, 0.6]);
    let mut masses = vec![centre];
    for (along, taper) in [([0.0, 0.3], TaperSide::X0), ([0.7, 1.0], TaperSide::X1)] {
        let mut wing = mass(f, [along[0], 0.2, along[1], 0.8], wing_h);
        wing.plan = Plan::Fan { taper };
        wing.roof = Roof::Flat;
        wing.wall = Some(wall.darker(0.12));
        wing.storeys = Some(1);
        masses.push(wing);
    }
    params(wall, roof, Some(glass), masses)
}

#[cfg(test)]
mod tests {
    use super::super::{Building, Kind, KindParams, Mass, Style, design};
    use super::*;
    use crate::colour::Colour;
    use crate::model::Model;
    use crate::recipe::Recipe as _;
    use crate::recipes::building::{DESIGN_MASSES, check_up_to};
    use crate::space::Side;

    /// A mass as the control test pins it: rect, base, height, roof, wall and storeys.
    type MassSummary = ([f32; 4], f32, f32, Roof, Option<Colour>, Option<u8>);

    fn factory_design(seed: u32, size: [f32; 3]) -> BuildingParams {
        let p = KindParams {
            kind: Kind::Factory,
            front: None,
            style: Some(Style::Industrial),
            features: Vec::new(),
        };
        let site = Site {
            size,
            seed,
            budget: 2000,
        };
        design(&p, &site)
    }

    fn taper_of(m: &Mass) -> TaperSide {
        match m.plan {
            Plan::Fan { taper } => taper,
            plan => panic!("expected a fan wing, got {plan:?}"),
        }
    }

    #[test]
    #[expect(
        clippy::float_cmp,
        reason = "the box fractions compared here are exact snapped grid values"
    )]
    fn factory_seed_1730_takes_the_grounded_end_wing_form() {
        // Both front orientations: the wings stay at the ends along the front axis.
        for size in [[12.0, 7.0, 9.0], [9.0, 7.0, 12.0]] {
            let d = factory_design(1730, size);
            assert_eq!(d.masses.len(), 3, "centre block and two wings");
            let fans: Vec<&Mass> = d
                .masses
                .iter()
                .filter(|m| matches!(m.plan, Plan::Fan { .. }))
                .collect();
            assert_eq!(fans.len(), 2, "one tapered wing at each end");
            for wing in &fans {
                assert_eq!(wing.y0, 0.0, "wing grounded");
                assert_eq!(wing.roof, Roof::Flat, "wing roof flat");
                assert!(wing.h > 0.0, "wing has height");
                assert!(
                    wing.rect.iter().all(|v| (0.0..=1.0).contains(v)),
                    "wing rect {:?} inside the box",
                    wing.rect
                );
            }
            // One wing touches a low box edge, the other a high one, whichever axis the
            // front runs along.
            let at_low = fans
                .iter()
                .find(|w| w.rect[0] == 0.0 || w.rect[1] == 0.0)
                .expect("a low-end wing");
            let at_high = fans
                .iter()
                .find(|w| w.rect[2] == 1.0 || w.rect[3] == 1.0)
                .expect("a high-end wing");
            assert_eq!(taper_of(at_low), TaperSide::X0, "low wing tapers x0");
            assert_eq!(taper_of(at_high), TaperSide::X1, "high wing tapers x1");
            let centre = d
                .masses
                .iter()
                .find(|m| m.plan == Plan::Rect)
                .expect("a central block");
            assert!(
                (centre.rect[0] == 0.0 && centre.rect[2] == 1.0)
                    || (centre.rect[1] == 0.0 && centre.rect[3] == 1.0),
                "centre spans across the box between the wings: {:?}",
                centre.rect
            );
            assert_eq!(centre.y0, 0.0, "centre grounded");
            for wing in &fans {
                assert!(wing.h < centre.h, "wings sit below the centre block");
            }
            check_up_to(&d, DESIGN_MASSES).unwrap_or_else(|e| panic!("{size:?}: {e}"));
            let p = KindParams {
                kind: Kind::Factory,
                front: None,
                style: Some(Style::Industrial),
                features: Vec::new(),
            };
            let site = Site {
                size,
                seed: 1730,
                budget: 2000,
            };
            let mut m = Model::new();
            Building::build(&p, &site, &mut m);
            assert!(m.tris() > 0 && m.tris() <= 2000, "built within budget");
        }
    }

    #[test]
    fn factory_sawtooth_form_is_the_unchanged_control() {
        // Seed 0 picks the sawtooth form; its design is pinned as it was before the
        // end-wing form existed, so the form stream must not shift any shared draw.
        let d = factory_design(0, [12.0, 7.0, 9.0]);
        assert_eq!(d.wall, Colour([140, 150, 169]));
        assert_eq!(d.roof_colour, Some(Colour([110, 118, 140])));
        assert_eq!(d.windows, Some(Colour([90, 160, 220])));
        assert_eq!(d.storeys, 1);
        assert_eq!(d.front, Side::S);
        assert!(
            d.masses.iter().all(|m| m.plan == Plan::Rect),
            "no fan wings in the sawtooth form"
        );
        let got: Vec<MassSummary> = d
            .masses
            .iter()
            .map(|m| (m.rect, m.y0, m.h, m.roof, m.wall, m.storeys))
            .collect();
        let want = vec![
            ([0.0, 0.0, 1.0, 1.0], 0.0, 0.35, Roof::Flat, None, Some(1)),
            (
                [0.0, 0.2, 1.0, 0.35],
                0.35,
                0.65,
                Roof::Barrel,
                Some(Colour([124, 133, 150])),
                Some(0),
            ),
            (
                [0.0, 0.35, 1.0, 0.450_000_02],
                0.35,
                0.65,
                Roof::Shed,
                Some(Colour([90, 160, 220])),
                Some(0),
            ),
            (
                [0.0, 0.450_000_02, 1.0, 0.6],
                0.35,
                0.65,
                Roof::Barrel,
                Some(Colour([115, 123, 139])),
                Some(0),
            ),
            (
                [0.0, 0.6, 1.0, 0.75],
                0.35,
                0.65,
                Roof::Barrel,
                Some(Colour([121, 129, 146])),
                Some(0),
            ),
            (
                [0.0, 0.75, 1.0, 0.85],
                0.35,
                0.65,
                Roof::Shed,
                Some(Colour([90, 160, 220])),
                Some(0),
            ),
            (
                [0.0, 0.85, 1.0, 1.0],
                0.35,
                0.65,
                Roof::Barrel,
                Some(Colour([114, 122, 137])),
                Some(0),
            ),
            (
                [0.0, 0.0, 1.0, 0.2],
                0.0,
                0.45,
                Roof::Barrel,
                Some(Colour([118, 126, 142])),
                Some(0),
            ),
        ];
        assert_eq!(got, want);
    }

    #[test]
    fn the_revised_kinds_design_valid_buildings() {
        for kind in [Kind::Soundstage, Kind::PoliceStation, Kind::Factory] {
            for seed in 0..3 {
                let p = KindParams {
                    kind,
                    front: None,
                    style: None,
                    features: Vec::new(),
                };
                let site = Site {
                    size: [12.0, 7.0, 9.0],
                    seed,
                    budget: 2000,
                };
                let d = design(&p, &site);
                check_up_to(&d, DESIGN_MASSES)
                    .unwrap_or_else(|e| panic!("{kind:?} seed {seed}: {e}"));
                let mut m = Model::new();
                Building::build(&p, &site, &mut m);
                assert!(m.tris() <= 2000, "{kind:?} seed {seed} is over budget");
            }
        }
    }
}
