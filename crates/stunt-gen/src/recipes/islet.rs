//! Islets (#2335): a lighthouse or tower on its rock, island or yard.
//!
//! Each kind builds in the box's own orientation from closed solids: a grey rocky outcrop (two
//! irregular rock tiers whose outline is drawn from the seed) under a lit lighthouse, a
//! square stone tower with a flat roof on a grass island ringed by a moat, or a lit lighthouse
//! beside a keeper's house on a paved yard.

use core::f32::consts::{FRAC_PI_4, PI, TAU};

use serde::Deserialize;
use stunt_core::contracts::EmissiveMaterial;

use crate::colour::LIGHTHOUSE_SHAFT_GLOW;
use crate::parts::mark::{Mark, On, mark, rect};
use crate::parts::post::post;
use crate::prelude::*;
use crate::solid::{BottomCap, PrismSpec, SideShading, prism, tube};

/// The islet recipe.
#[derive(Clone, Copy, Debug)]
pub struct Islet;

/// Which islet a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A grey rocky outcrop with a white lighthouse, a red band and a lit lantern.
    Lighthouse,
    /// A square grey tower with a flat roof and a pennant on a grass island ringed by a moat.
    MoatTower,
    /// A lighthouse beside a low keeper's house under a hip roof, with no island.
    KeepersLight,
}

/// A feature some islet kinds add.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Feature {
    /// A lighthouse with no gallery or cap, ending in a bare lantern.
    Plain,
}

/// What an islet row says.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which islet it is.
    pub kind: Kind,
    /// The extra features its kind draws.
    #[serde(default)]
    pub features: Vec<Feature>,
}

impl Recipe for Islet {
    const NAME: &'static str = "islet";
    /// The smallest real budget (`stunt_gen::budget` never gives less): the rock tiers and the
    /// main landmark fit within it.
    const FLOOR: u32 = 200;
    const FIT: FitMode = FitMode::Exact;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let Ok(bounds) = site.box3() else {
            return;
        };
        let mut budget = site.budget();
        let plain = p.features.contains(&Feature::Plain);
        match p.kind {
            Kind::Lighthouse => {
                lighthouse(bounds, plain, &mut site.rng("outline"), &mut budget, m);
            }
            Kind::MoatTower => moat_tower(bounds, &mut budget, m),
            Kind::KeepersLight => keepers_light(bounds, &mut budget, m),
        }
        m.ground_swatches()
            .ground(GroundKind::Water, |c| c == swatch::WATER.0);
    }

    fn check(p: &Params) -> Result<(), RecipeError> {
        if p.features.contains(&Feature::Plain) && p.kind != Kind::Lighthouse {
            return Err(RecipeError::invalid("plain is only for a lighthouse"));
        }
        Ok(())
    }
}

/// The sides of a rock tier's outline.
const ROCK_SIDES: usize = 14;

/// One rock tier as shares of `b`: an irregular frustum about `centre` (`x`, `z`) with half
/// extents `half` at its foot, from `y[0]` to `y[1]`, its top `top` times its foot, each corner's
/// reach drawn from `rng` between 0.8 and 1 of `half`. Open underneath.
fn rock(b: Box3, centre: [f32; 2], half: [f32; 2], y: [f32; 2], top: f32, rng: &mut Rng) -> Solid {
    let reach: [f32; ROCK_SIDES] = core::array::from_fn(|_| rng.range(0.8, 1.0));
    let unit = tube(
        &[([0.0, y[0], 0.0], 1.0), ([0.0, y[1], 0.0], top)],
        ROCK_SIDES,
        0.0,
    );
    let step = TAU / ROCK_SIDES as f32;
    unit.map(|[x, yy, z]| {
        let angle = z.atan2(x).rem_euclid(TAU);
        let mut best = (f32::INFINITY, 1.0);
        let mut corner = 0.0f32;
        for &r in &reach {
            let gap = (angle - corner).abs().min(TAU - (angle - corner).abs());
            if gap < best.0 {
                best = (gap, r);
            }
            corner += step;
        }
        b.point_at([
            centre[0] + x * half[0] * best.1,
            yy,
            centre[1] + z * half[1] * best.1,
        ])
    })
}

/// Adds `solid` in `colour`, flat-shaded, to `m` when `budget` can pay for it.
fn add(m: &mut Model, budget: &mut Budget, solid: Solid, colour: Colour) {
    m.try_add_solid(budget, solid, colour, Look::Flat);
}

/// Adds a closed box over the shares `lo` to `hi` of `b` when `budget` can pay for it.
fn add_box(m: &mut Model, budget: &mut Budget, b: Box3, lo: [f32; 3], hi: [f32; 3], c: Colour) {
    m.try_add_box(budget, b.point_at(lo), b.point_at(hi), c);
}

/// An upright `sides`-sided prism (apex up when `top` is zero) of foot radius `r` metres and top
/// radius `top` times `r`, standing at the share `at` (`x`, `z`) of `b` from `y[0]` to `y[1]`.
fn upright(b: Box3, at: [f32; 2], y: [f32; 2], r: f32, top: f32, sides: usize) -> Solid {
    let spec = PrismSpec {
        sides,
        top_radius: top,
        phase_radians: FRAC_PI_4,
        side_shading: SideShading::Faceted,
        bottom_cap: BottomCap::Capped,
    };
    let foot = b.point_at([at[0], y[0], at[1]]);
    let height = (y[1] - y[0]) * b.height();
    prism(spec).scale([r, height, r]).translate(foot)
}

/// The night glow of a lighthouse's red band, which lamp light leaves dark.
const BAND_GLOW: [u8; 3] = [120, 26, 16];
/// A lit lantern's warm glass.
const LANTERN: Colour = Colour::rgb(0xf0, 0xd8, 0x90);
/// The palette entry a lantern's lamp glows in.
const LAMP_INDEX: u8 = 218;

/// A lighthouse's white shaft, from `y[0]` to `y[1]`, with its red band painted round it.
fn shaft_with_band(b: Box3, at: [f32; 2], y: [f32; 2], r: f32, span: f32) -> Model {
    let mut shaft = Model::new();
    let solid = upright(b, at, y, r, SHAFT_TAPER, 8);
    let look = Look::Emissive(EmissiveMaterial::night(LIGHTHOUSE_SHAFT_GLOW));
    shaft.add(solid, swatch::WHITE, look);
    let centre = b.point_at([at[0], 0.0, at[1]]);
    let [low, high] = [y[0], y[1]].map(|v| b.point_at([0.0, v, 0.0])[1]);
    // The distance from the axis to a facet's middle at the height `h`.
    let apothem = |h: f32| {
        let taper = 1.0 - (1.0 - SHAFT_TAPER) * (h - low) / (high - low);
        r * taper * (PI / 8.0).cos()
    };
    let [from, to] = [0.45, 0.53].map(|s| b.point_at([0.0, y[0] + s * span, 0.0])[1]);
    let [wide, narrow] = [from, to].map(|h| 2.0 * apothem(h) * (PI / 8.0).tan());
    let inset = 0.5 * (wide - narrow) / wide;
    for k in 0..8 {
        // `upright`'s corners are at `FRAC_PI_4` and every eighth of a turn from it.
        let angle = FRAC_PI_4 + (k as f32 + 0.5) * TAU / 8.0;
        let (sin, cos) = angle.sin_cos();
        let out = |h: f32| {
            [
                centre[0] + apothem(h) * cos,
                h,
                centre[2] + apothem(h) * sin,
            ]
        };
        let [bottom, top] = [out(from), out(to)];
        let u = [wide * sin, 0.0, -wide * cos];
        let band = Mark {
            frame: FaceFrame {
                o: [bottom[0] - 0.5 * u[0], bottom[1], bottom[2] - 0.5 * u[2]],
                u,
                v: [top[0] - bottom[0], top[1] - bottom[1], top[2] - bottom[2]],
            },
            reach: 0.02 * r,
            ring: vec![[0.0, 0.0], [1.0, 0.0], [1.0 - inset, 1.0], [inset, 1.0]],
            colour: swatch::RED,
            look: Some(Look::Emissive(EmissiveMaterial::night(BAND_GLOW))),
        };
        band.lay(&mut shaft, &mut Budget(u32::MAX));
    }
    shaft
}

/// The radius of a lighthouse shaft's top over its foot's.
const SHAFT_TAPER: f32 = 0.75;

/// A lighthouse at the share `at` (`x`, `z`) of `b`, rising from `y[0]` to `y[1]`, its tower
/// `r` metres in radius at the foot, with a red band and a lit lantern; a full one adds a gallery
/// under its lantern and a red cap over it, a `plain` one ends in a taller bare lantern.
fn tower_light(
    b: Box3,
    at: [f32; 2],
    y: [f32; 2],
    r: f32,
    plain: bool,
    budget: &mut Budget,
    m: &mut Model,
) {
    let span = y[1] - y[0];
    let [foot, shaft, lamp] = [y[0], y[0] + 0.72 * span, y[0] + 0.86 * span];
    m.try_add(budget, shaft_with_band(b, at, [foot, shaft], r, span));
    let lantern_y = if plain {
        [shaft, y[1]]
    } else {
        let deck = shaft + 0.03 * span;
        add(
            m,
            budget,
            upright(b, at, [shaft, deck], 1.2 * r, 1.0, 8),
            swatch::BLACK,
        );
        [deck, lamp]
    };
    let mut lantern = Model::new();
    lantern.add(
        upright(b, at, lantern_y, 0.6 * r, 1.0, 8),
        LANTERN,
        Look::NightLit,
    );
    let centre = b.point_at([at[0], f32::midpoint(lantern_y[0], lantern_y[1]), at[1]]);
    lantern.lamp(centre, LAMP_INDEX);
    m.try_add(budget, lantern);
    if !plain {
        add(
            m,
            budget,
            upright(b, at, [lamp, y[1]], 0.8 * r, 0.0, 8),
            swatch::RED,
        );
    }
}

/// The lighthouse rock's grey stone.
const OUTCROP_ROCK: Colour = Colour::hex(0x8a_84_80);
/// The lighthouse rock's upper tier, a shade darker.
const OUTCROP_TOP: Colour = Colour::hex(0x7a_74_70);

/// A grey two-tier rocky outcrop built x-long with a white lighthouse standing on it; a `plain`
/// one has no gallery or cap.
fn lighthouse(b: Box3, plain: bool, rng: &mut Rng, budget: &mut Budget, m: &mut Model) {
    let foot = rock(b, [0.5, 0.5], [0.5, 0.5], [0.0, 0.3], 0.8, rng);
    // The drawn outline falls short of the box, so the whole outcrop is spread to its sides.
    let span = |pick: fn([f32; 3]) -> f32| {
        foot.verts
            .iter()
            .map(|&v| pick(v))
            .fold((f32::MAX, f32::MIN), |(lo, hi), v| (lo.min(v), hi.max(v)))
    };
    let (across, along) = (span(|[x, _, _]| x), span(|[_, _, z]| z));
    let [[min_x, _, min_z], [width, _, length]] = [b.min(), b.size()];
    let onto_x = |x: f32| min_x + (x - across.0) / (across.1 - across.0) * width;
    let onto_z = |z: f32| min_z + (z - along.0) / (along.1 - along.0) * length;
    let spread = |solid: Solid| solid.map(|[x, y, z]| [onto_x(x), y, onto_z(z)]);
    add(m, budget, spread(foot), OUTCROP_ROCK);
    add(
        m,
        budget,
        spread(rock(b, [0.47, 0.55], [0.36, 0.34], [0.28, 0.42], 0.85, rng)),
        OUTCROP_TOP,
    );
    let [x, _, z] = b.point_at([0.45, 0.0, 0.58]);
    let at = [(onto_x(x) - min_x) / width, (onto_z(z) - min_z) / length];
    // The tower stays round, so it grows by about the mean of the two spreads.
    let grow = f32::midpoint(width / (across.1 - across.0), length / (along.1 - along.0));
    let r = 0.07 * b.width().min(b.length()) * grow;
    tower_light(b, at, [0.3, 1.0], r, plain, budget, m);
}

/// The box of `b` over the shares `lo` to `hi`.
fn sub_box(b: Box3, lo: [f32; 3], hi: [f32; 3]) -> Box3 {
    Box3::from_min_max(b.point_at(lo), b.point_at(hi)).unwrap_or(b)
}

/// The keeper's house walls, with a door and two windows toward `+z` and two windows behind.
fn house_walls(b: Box3) -> Model {
    let (lo, hi) = ([0.04, 0.025, 0.08], [0.66, 0.13, 0.72]);
    let mut house = Model::new();
    house.try_add_box(
        &mut Budget(u32::MAX),
        b.point_at(lo),
        b.point_at(hi),
        swatch::WALL,
    );
    let walls = sub_box(b, lo, hi);
    let ([x0, y0, _], [x1, y1, _]) = (lo, hi);
    let across = |x: f32| (x - x0) / (x1 - x0);
    let up = |y: f32| (y - y0) / (y1 - y0);
    let mut paint = |on: On, x: [f32; 2], y: [f32; 2], colour: Colour| {
        let ring = rect([across(x[0]), across(x[1])], [up(y[0]), up(y[1])]);
        mark(walls, on, FLUSH, &ring, colour).lay(&mut house, &mut Budget(u32::MAX));
    };
    paint(
        On::Front(1.0),
        [0.16, 0.26],
        [0.025, 0.105],
        swatch::DARK_WOOD,
    );
    for x in [0.34, 0.50] {
        paint(On::Front(1.0), [x, x + 0.10], [0.06, 0.105], swatch::GLASS);
    }
    for x in [0.18, 0.42] {
        paint(On::Back(0.0), [x, x + 0.10], [0.06, 0.105], swatch::GLASS);
    }
    house
}

/// A lighthouse beside a low keeper's house, in `b`.
fn keepers_light(b: Box3, budget: &mut Budget, m: &mut Model) {
    // 1. Paved apron over the whole footprint.
    add_box(
        m,
        budget,
        b,
        [0.0, 0.0, 0.0],
        [1.0, 0.025, 1.0],
        swatch::GREY,
    );
    // 2. The tower in the +x, +z corner, giving the top of the box.
    let r = 0.075 * b.width().min(b.length());
    tower_light(b, [0.86, 0.84], [0.0, 1.0], r, false, budget, m);
    // 3. The low keeper's house walls, with their door and windows.
    m.try_add(budget, house_walls(b));
    // 4. Hip roof: eave over the walls up to a short ridge along x at z 0.40.
    let roof = crate::solid::taper_box([0.18 / 0.66, 0.18 / 0.66, 0.5, 0.5], true).fit(
        b.point_at([0.02, 0.13, 0.05]),
        b.point_at([0.68, 0.25, 0.75]),
    );
    add(m, budget, roof, swatch::BRICK);
    // 5. Chimney through the roof near its ridge.
    add_box(
        m,
        budget,
        b,
        [0.30, 0.16, 0.36],
        [0.38, 0.29, 0.44],
        swatch::BRICK.darker(0.2),
    );
    // 6. Covered passage from the house toward the tower, with a flat cap.
    add_box(
        m,
        budget,
        b,
        [0.66, 0.025, 0.62],
        [0.82, 0.10, 0.72],
        swatch::WALL,
    );
    add_box(
        m,
        budget,
        b,
        [0.645, 0.10, 0.605],
        [0.835, 0.112, 0.735],
        swatch::BRICK,
    );
    // 7. Low white fence along the -z edge.
    for x in [0.05, 0.30, 0.55, 0.80] {
        add_box(
            m,
            budget,
            b,
            [x, 0.025, 0.020],
            [x + 0.018, 0.08, 0.035],
            swatch::WHITE,
        );
    }
    add_box(
        m,
        budget,
        b,
        [0.04, 0.055, 0.024],
        [0.84, 0.068, 0.031],
        swatch::WHITE,
    );
}

/// The moat tower's stone.
const TOWER_STONE: Colour = swatch::CONCRETE;

/// The tower's footprint as shares of the box: `[x0, z0, x1, z1]`.
const TOWER: [f32; 4] = [0.35, 0.34, 0.65, 0.66];
/// The tower's wall top, and 0.02 above the foot of its mast, shares of the box height.
const TOWER_Y: (f32, f32) = (0.79, 0.81);
/// How far a wall's painted mark reaches, a share of the wall box's depth behind it.
const FLUSH: f32 = 0.001;

/// A 16-sided drum about the middle of `b` from `y[0]` to `y[1]`, with half widths `half` in
/// `x` and `z`.
fn oval(b: Box3, y: [f32; 2], half: [f32; 2]) -> Solid {
    let foot = b.point_at([0.5, y[0], 0.5]);
    let [x, _, z] = foot;
    upright(b, [0.5, 0.5], y, 1.0, 1.0, 16)
        .map(|[px, py, pz]| [x + (px - x) * half[0], py, z + (pz - z) * half[1]])
}

/// The moat tower's walls, with a door toward `+z` and two arrow slits on every face.
fn tower_walls(b: Box3) -> Model {
    let [x0, z0, x1, z1] = TOWER;
    let [foot, top] = [0.02, TOWER_Y.0];
    let (lo, hi) = ([x0, foot, z0], [x1, top, z1]);
    let mut tower = Model::new();
    tower.try_add_box(
        &mut Budget(u32::MAX),
        b.point_at(lo),
        b.point_at(hi),
        TOWER_STONE,
    );
    let walls = sub_box(b, lo, hi);
    let share = |[from, to]: [f32; 2], v: f32| (v - from) / (to - from);
    let mut paint = |on: On, side: [f32; 2], along: [f32; 2], y: [f32; 2], colour: Colour| {
        let ring = rect(
            along.map(|v| share(side, v)),
            y.map(|v| share([foot, top], v)),
        );
        mark(walls, on, FLUSH, &ring, colour).lay(&mut tower, &mut Budget(u32::MAX));
    };
    paint(
        On::Front(1.0),
        [x0, x1],
        [0.46, 0.54],
        [0.02, 0.16],
        swatch::DARK_WOOD,
    );
    for y in [0.4f32, 0.58] {
        let y = [y, y + 0.08];
        paint(On::Back(0.0), [x0, x1], [0.49, 0.51], y, swatch::BLACK);
        paint(On::Front(1.0), [x0, x1], [0.49, 0.51], y, swatch::BLACK);
        paint(On::Left(0.0), [z0, z1], [0.49, 0.51], y, swatch::BLACK);
        paint(On::Right(1.0), [z0, z1], [0.49, 0.51], y, swatch::BLACK);
    }
    tower
}

/// A blue moat ring round a grass island, a square grey tower with a darker parapet, arrow
/// slits on every face, a dark door toward `+z` with a plank bridge over the moat, a flat wooden
/// roof with low blocks round it and a green pennant.
fn moat_tower(b: Box3, budget: &mut Budget, m: &mut Model) {
    let [rx, rz] = [0.5 * b.width(), 0.5 * b.length()];
    add(m, budget, oval(b, [0.0, 0.01], [rx, rz]), swatch::WATER);
    add(
        m,
        budget,
        oval(b, [0.0, 0.025], [0.72 * rx, 0.72 * rz]),
        swatch::GRASS,
    );
    let [x0, z0, x1, z1] = TOWER;
    let (wall_top, apex) = TOWER_Y;
    m.try_add(budget, tower_walls(b));
    let lip = 0.02;
    add_box(
        m,
        budget,
        b,
        [x0 - lip, wall_top - 0.06, z0 - lip],
        [x1 + lip, wall_top, z1 + lip],
        TOWER_STONE.darker(0.2),
    );
    // The roof people stand on.
    add_box(
        m,
        budget,
        b,
        [x0 + lip, wall_top, z0 + lip],
        [x1 - lip, wall_top + 0.004, z1 - lip],
        swatch::WOOD,
    );
    // Low blocks on the lip: a corner and a side middle, seven by three hundredths in plan.
    let (xm, zm) = (f32::midpoint(x0, x1), f32::midpoint(z0, z1));
    let (long, across) = (0.07, 0.03);
    let [west, east] = [x0 - lip, x1 + lip];
    let [north, south] = [z0 - lip, z1 + lip];
    let along_x = [west, xm - 0.5 * long, east - long]
        .into_iter()
        .flat_map(|x| [north, south - across].map(|z| ([x, z], [long, across])));
    let along_z = [west, east - across].map(|x| ([x, zm - 0.5 * long], [across, long]));
    for ([x, z], [dx, dz]) in along_x.chain(along_z) {
        add_box(
            m,
            budget,
            b,
            [x, wall_top, z],
            [x + dx, wall_top + 0.03, z + dz],
            TOWER_STONE.darker(0.2),
        );
    }
    add_box(
        m,
        budget,
        b,
        [0.45, 0.02, z1],
        [0.55, 0.035, 0.97],
        swatch::WOOD,
    );
    let mast = b.point_at([0.5, apex - 0.02, 0.5]);
    let mast_top = b.point_at([0.5, 1.0, 0.5])[1];
    let half = 0.006 * b.width();
    m.try_add(budget, post(mast, mast_top - mast[1], half, swatch::GREY));
    add_box(
        m,
        budget,
        b,
        [0.505, 0.955, 0.497],
        [0.6, 0.995, 0.503],
        swatch::GREEN,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::budget;
    use crate::testing::{
        CheckOpts, check_recipe, corners_in, materials_in, recipe_case, row_mesh, toml_row,
    };
    use stunt_core::contracts::Activation;

    #[test]
    fn islet_fills_its_box_within_its_budget() {
        let cases = [
            recipe_case("lighthouse", r#"{ kind = "lighthouse" }"#),
            recipe_case("plain", r#"{ kind = "lighthouse", features = ["plain"] }"#),
            recipe_case("moat_tower", r#"{ kind = "moat_tower" }"#),
            recipe_case("keepers_light", r#"{ kind = "keepers_light" }"#),
        ];
        check_recipe::<Islet>(
            &cases,
            &[(85, 1), (43, 0), (106, 0), (40, 0)],
            CheckOpts {
                fit: Islet::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    /// The mesh of the row `params` in a `size` box with `seed` at a full budget.
    fn mesh(params: &str, size: [f32; 3], seed: u32) -> stunt_core::world::OpenModelMesh {
        row_mesh::<Islet>(params, size, seed, 2000)
    }

    /// The height of the highest corner painted `colour`.
    fn top_of(m: &stunt_core::world::OpenModelMesh, colour: Colour) -> f32 {
        corners_in(m, colour)
            .iter()
            .map(|p| p[1])
            .fold(f32::NEG_INFINITY, f32::max)
    }

    #[test]
    fn the_moat_tower_has_a_flat_roof_people_can_stand_on() {
        let size = [13.2, 19.2, 13.9];
        let m = mesh(r#"{ kind = "moat_tower" }"#, size, 1);
        let [x0, z0, x1, z1] = TOWER;
        let inner = |p: &[f32; 3]| {
            let from = |v: f32, side: f32, a: f32, b: f32| {
                (v / side + 0.5 - f32::midpoint(a, b)).abs() < 0.25 * (b - a)
            };
            from(p[0], size[0], x0, x1) && from(p[2], size[2], z0, z1)
        };
        for ((tri, _), colours) in m.triangles.iter().zip(&m.corner_colours) {
            for (p, c) in tri.iter().zip(colours) {
                if p[1] > TOWER_Y.0 * size[1] + 1e-3 && inner(p) {
                    assert!(
                        *c == swatch::GREY.0 || *c == swatch::GREEN.0,
                        "{p:?} stands on the roof"
                    );
                }
            }
        }
    }

    #[test]
    fn the_band_doors_and_windows_are_decals_at_each_rows_budget() {
        // Two triangles a mark: eight facets of band, a door and eight slits, and five house
        // marks with the band. A slab in a mark's place would add none.
        for (params, size, (tris, placed), marks) in [
            (LIGHTHOUSE, [14.0, 9.2, 12.0], (85, 1), 8),
            (PLAIN, [14.0, 9.0, 12.0], (43, 0), 8),
            (
                r#"{ kind = "moat_tower" }"#,
                [13.18, 19.22, 13.91],
                (106, 0),
                9,
            ),
            (
                r#"{ kind = "keepers_light" }"#,
                [6.04, 5.18, 4.38],
                (40, 0),
                13,
            ),
        ] {
            let m = row_mesh::<Islet>(params, size, 1, budget(tris, placed));
            assert_eq!(m.decals, 2 * marks, "{params}");
        }
    }

    const LIGHTHOUSE: &str = r#"{ kind = "lighthouse" }"#;
    const PLAIN: &str = r#"{ kind = "lighthouse", features = ["plain"] }"#;
    const ROCK: [f32; 3] = [14.0, 9.25, 12.0];

    #[test]
    fn the_lighthouse_is_lit_and_the_moat_tower_is_not() {
        let lit = mesh(LIGHTHOUSE, ROCK, 1);
        assert_eq!(lit.lamps.len(), 1);
        assert!(lit.triangles.iter().any(|(_, paint)| *paint != 0));
        for row in [LIGHTHOUSE, PLAIN] {
            let m = mesh(row, ROCK, 1);
            let white = materials_in(&m, swatch::WHITE);
            assert!(!white.is_empty(), "{row}");
            for (_, _, material) in white {
                assert_eq!(material, EmissiveMaterial::night(LIGHTHOUSE_SHAFT_GLOW));
                assert_eq!(material.activation, Activation::NightGated);
            }
            // The band and the full lighthouse's cap share a red; the cap stands higher.
            let (cap, band): (Vec<_>, Vec<_>) = materials_in(&m, swatch::RED)
                .into_iter()
                .partition(|(corners, _, _)| corners.iter().all(|p| p[1] > 0.8 * ROCK[1]));
            assert!(!band.is_empty(), "{row}");
            for (_, _, material) in band {
                assert_eq!(material, EmissiveMaterial::night(BAND_GLOW));
                assert_eq!(material.activation, Activation::NightGated);
            }
            assert_eq!(cap.is_empty(), row == PLAIN, "{row}");
            assert!(cap.iter().all(|(_, slot, _)| *slot == 0), "{row}");
            let lantern = materials_in(&m, LANTERN);
            assert!(!lantern.is_empty() && lantern.iter().all(|(_, slot, _)| *slot == 0));
        }
        let dark = mesh(r#"{ kind = "moat_tower" }"#, [13.2, 19.2, 13.9], 1);
        assert!(dark.lamps.is_empty());
        assert!(dark.triangles.iter().all(|(_, paint)| *paint == 0));
        assert!(dark.materials.is_empty());
    }

    #[test]
    fn the_keepers_light_draws_every_piece_at_its_own_budget_and_keeps_a_lamp() {
        let params = r#"{ kind = "keepers_light" }"#;
        let size = [6.04, 5.18, 4.38];
        let own = row_mesh::<Islet>(params, size, 1, budget(40, 0));
        let huge = row_mesh::<Islet>(params, size, 1, 20_000);
        assert_eq!(
            own.triangles.len(),
            huge.triangles.len(),
            "a piece was dropped"
        );
        assert_eq!(own.lamps.len(), 1);
    }

    #[test]
    fn plain_has_no_gallery_or_cap() {
        let full = mesh(LIGHTHOUSE, ROCK, 1);
        let plain = mesh(PLAIN, ROCK, 1);
        assert!(
            top_of(&full, swatch::BLACK) > 0.0,
            "full lighthouse has no gallery"
        );
        assert!(
            top_of(&plain, swatch::BLACK).is_infinite(),
            "plain lighthouse has a gallery"
        );
        assert!(
            top_of(&full, swatch::RED) > 0.95 * ROCK[1],
            "full lighthouse has no cap"
        );
        assert!(
            top_of(&plain, swatch::RED) < 0.8 * ROCK[1],
            "plain lighthouse has a cap"
        );
    }

    #[test]
    fn plain_is_only_for_lighthouses() {
        let row = toml_row(r#"{ kind = "moat_tower", features = ["plain"] }"#);
        assert!(check_row("islet", row).is_err());
    }

    #[test]
    fn rock_outlines_differ_by_seed() {
        assert_ne!(
            mesh(LIGHTHOUSE, ROCK, 0x04F8),
            mesh(LIGHTHOUSE, ROCK, 0x04F9)
        );
    }
}
