//! Islets (#2335): a rock or island carrying a landmark.
//!
//! Each kind stands one or two rock tiers (irregular frustums whose outline is drawn from the
//! seed, so siblings differ) in the box's own orientation, then builds its landmark on them from
//! closed solids: a brown butte with a dark flat top and talus at its foot, a prison island with
//! a cell block, a lighthouse, a water tower and sheds, or a grey outcrop with a lit lighthouse.

use core::f32::consts::{FRAC_PI_4, TAU};

use serde::Deserialize;

use crate::parts::cable::strut;
use crate::prelude::*;
use crate::solid::{BottomCap, PrismSpec, SideShading, prism, taper_box, tube};

/// The islet recipe.
#[derive(Clone, Copy, Debug)]
pub struct Islet;

/// Which islet a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A brown fluted rock butte with a dark flat top and talus round its foot.
    Butte,
    /// A long rocky island carrying a cell block, a lighthouse, a water tower and sheds.
    Prison,
    /// A grey rocky outcrop with a white lighthouse, a red band and a lit lantern.
    Lighthouse,
}

/// What an islet row says.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which islet it is.
    pub kind: Kind,
}

impl Recipe for Islet {
    const NAME: &'static str = "islet";
    /// The smallest real budget (`stunt_gen::budget` never gives less): the rock tiers and the
    /// main landmark fit within it.
    const FLOOR: u32 = 200;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let Ok(bounds) = site.box3() else {
            return;
        };
        let mut budget = site.budget();
        let mut rng = site.rng("outline");
        match p.kind {
            Kind::Butte => butte(bounds, &mut site.rng("talus"), &mut budget, m),
            Kind::Prison => prison(bounds, &mut rng, &mut budget, m),
            Kind::Lighthouse => lighthouse(bounds, &mut rng, &mut budget, m),
        }
    }
}

/// The sides of a rock tier's outline.
const ROCK_SIDES: usize = 14;

/// One rock tier as shares of `b`: an irregular frustum about `centre` (`x`, `z`) with half
/// extents `half` at its foot, from `y[0]` to `y[1]`, its top `top` times its foot, each corner's
/// reach drawn from `rng` between 0.8 and 1 of `half`. Open underneath.
fn rock(b: Box3, centre: [f32; 2], half: [f32; 2], y: [f32; 2], top: f32, rng: &mut Rng) -> Solid {
    let mut reach = [1.0f32; ROCK_SIDES];
    for r in &mut reach {
        *r = rng.range(0.8, 1.0);
    }
    let unit = tube(
        &[([0.0, y[0], 0.0], 1.0), ([0.0, y[1], 0.0], top)],
        ROCK_SIDES,
        0.0,
    );
    let step = TAU / 14.0;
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

/// The butte's rock.
const BUTTE_ROCK: Colour = Colour::hex(0x93_6f_55);
/// The butte's fallen blocks, a shade lighter than its rock.
const BUTTE_TALUS: Colour = swatch::WOOD;

/// The butte's body rings: height share and reach (a share of the box each way).
const BUTTE_RINGS: [(f32, f32); 3] = [(0.0, 0.46), (0.6, 0.4), (0.97, 0.35)];

/// A brown rock butte: a 16-sided body narrowing in three rings, a darker flat top and ten
/// tumbled blocks round its foot, placed from `rng`.
fn butte(b: Box3, rng: &mut Rng, budget: &mut Budget, m: &mut Model) {
    let rings = BUTTE_RINGS.map(|(y, r)| ([0.0, y, 0.0], r));
    let body = tube(&rings, 16, 0.0).map(|[x, y, z]| b.point_at([0.5 + x, y, 0.5 + z]));
    add(m, budget, body, BUTTE_ROCK);
    let top = tube(
        &[([0.0, 0.97, 0.0], 0.345), ([0.0, 1.0, 0.0], 0.32)],
        16,
        0.0,
    )
    .map(|[x, y, z]| b.point_at([0.5 + x, y, 0.5 + z]));
    add(m, budget, top, swatch::DARK_WOOD);
    let mut angle = 0.0f32;
    for _ in 0..10 {
        let a = angle + 0.35 * rng.unit();
        let w = rng.range(0.05, 0.075);
        let h = rng.range(0.03, 0.07);
        let (cx, cz) = (0.5 + 0.46 * a.cos(), 0.5 + 0.46 * a.sin());
        if let Ok(piece) = Box3::try_new(
            b.point_at([cx - w / 2.0, 0.0, cz - w / 2.0]),
            b.point_at([cx + w / 2.0, h, cz + w / 2.0]),
        ) {
            add(
                m,
                budget,
                taper_box([0.3; 4], true).fit_box(piece),
                BUTTE_TALUS,
            );
        }
        angle += TAU / 10.0;
    }
}

/// The prison island's shore rock.
const SHORE_ROCK: Colour = Colour::hex(0x8a_7a_5a);
/// The prison island's upper hill.
const HILL_ROCK: Colour = Colour::hex(0x7a_74_48);
/// The cell block's cream walls.
const CELL_WALL: Colour = Colour::hex(0xd8_d0_b8);
/// A lit lantern's warm glass.
const LANTERN: Colour = Colour::rgb(0xf0, 0xd8, 0x90);
/// The palette entry a lantern's lamp glows in.
const LAMP_INDEX: u8 = 218;

/// A lighthouse at the share `at` (`x`, `z`) of `b`, rising from `y[0]` to `y[1]` (the cap's
/// apex), its tower `r` metres across at the foot, with a red band, a gallery when `gallery`, a
/// lit lantern and a red cap.
fn tower_light(
    b: Box3,
    at: [f32; 2],
    y: [f32; 2],
    r: f32,
    gallery: bool,
    budget: &mut Budget,
    m: &mut Model,
) {
    let span = y[1] - y[0];
    let [foot, shaft, lamp] = [y[0], y[0] + 0.72 * span, y[0] + 0.86 * span];
    add(
        m,
        budget,
        upright(b, at, [foot, shaft], r, 0.75, 8),
        swatch::WHITE,
    );
    let band = [foot + 0.45 * span, foot + 0.53 * span];
    add(
        m,
        budget,
        upright(b, at, band, 0.9 * r * 1.04, 0.97, 8),
        swatch::RED,
    );
    let mut lantern_y = [shaft, lamp];
    if gallery {
        let deck = shaft + 0.03 * span;
        add(
            m,
            budget,
            upright(b, at, [shaft, deck], 1.2 * r, 1.0, 8),
            swatch::BLACK,
        );
        lantern_y[0] = deck;
    }
    let mut lantern = Model::new();
    lantern.add(
        upright(b, at, lantern_y, 0.6 * r, 1.0, 8),
        LANTERN,
        Look::NightLit,
    );
    let centre = b.point_at([at[0], f32::midpoint(lantern_y[0], lantern_y[1]), at[1]]);
    lantern.lamp(centre, LAMP_INDEX);
    m.try_add(budget, lantern);
    add(
        m,
        budget,
        upright(b, at, [lamp, y[1]], 0.8 * r, 0.0, 8),
        swatch::RED,
    );
}

/// A long low island built z-long: shore rock, a hill toward `+z` carrying a cream cell block
/// with a dark window band, a lighthouse near the `+z` end, a water tower on legs and two sheds
/// on the low `-z` tail.
fn prison(b: Box3, rng: &mut Rng, budget: &mut Budget, m: &mut Model) {
    add(
        m,
        budget,
        rock(b, [0.5, 0.5], [0.5, 0.5], [0.0, 0.12], 0.9, rng),
        SHORE_ROCK,
    );
    add(
        m,
        budget,
        rock(b, [0.5, 0.64], [0.42, 0.3], [0.1, 0.42], 0.7, rng),
        HILL_ROCK,
    );
    add_box(
        m,
        budget,
        b,
        [0.36, 0.3, 0.52],
        [0.64, 0.54, 0.76],
        CELL_WALL,
    );
    add_box(
        m,
        budget,
        b,
        [0.355, 0.47, 0.515],
        [0.645, 0.5, 0.765],
        swatch::GLASS,
    );
    let r = 0.025 * b.width().min(b.length());
    tower_light(b, [0.5, 0.84], [0.3, 1.0], r, false, budget, m);
    let (cx, cz) = (0.66, 0.6);
    for [dx, dz] in [[-1.0f32, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]] {
        let foot = b.point_at([cx + 0.02 * dx, 0.3, cz + 0.01 * dz]);
        let head = b.point_at([cx + 0.012 * dx, 0.58, cz + 0.006 * dz]);
        m.try_add(budget, strut(foot, head, 0.15 * r, swatch::GREY));
    }
    add(
        m,
        budget,
        upright(b, [cx, cz], [0.58, 0.66], 1.6 * r, 1.0, 8),
        swatch::GREY,
    );
    for (x, z) in [(0.42f32, 0.16f32), (0.57, 0.26)] {
        add_box(
            m,
            budget,
            b,
            [x - 0.06, 0.1, z - 0.04],
            [x + 0.06, 0.2, z + 0.04],
            CELL_WALL,
        );
        if let Ok(piece) = Box3::try_new(
            b.point_at([x - 0.06, 0.2, z - 0.04]),
            b.point_at([x + 0.06, 0.25, z + 0.04]),
        ) {
            add(
                m,
                budget,
                taper_box([0.0, 0.0, 0.5, 0.5], true).fit_box(piece),
                swatch::CONCRETE,
            );
        }
    }
}

/// The lighthouse rock's grey stone.
const OUTCROP_ROCK: Colour = Colour::hex(0x8a_84_80);
/// The lighthouse rock's upper tier, a shade darker.
const OUTCROP_TOP: Colour = Colour::hex(0x7a_74_70);

/// A grey two-tier rocky outcrop built x-long with a white lighthouse standing on it.
fn lighthouse(b: Box3, rng: &mut Rng, budget: &mut Budget, m: &mut Model) {
    add(
        m,
        budget,
        rock(b, [0.5, 0.5], [0.5, 0.5], [0.0, 0.3], 0.8, rng),
        OUTCROP_ROCK,
    );
    add(
        m,
        budget,
        rock(b, [0.47, 0.55], [0.36, 0.34], [0.28, 0.42], 0.85, rng),
        OUTCROP_TOP,
    );
    let r = 0.07 * b.width().min(b.length());
    tower_light(b, [0.45, 0.58], [0.3, 1.0], r, true, budget, m);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{CheckOpts, check_recipe, recipe_case, toml_row};

    #[test]
    fn islet_fills_its_box_within_its_budget() {
        let cases = [
            recipe_case("butte", r#"{ kind = "butte" }"#),
            recipe_case("prison", r#"{ kind = "prison" }"#),
            recipe_case("lighthouse", r#"{ kind = "lighthouse" }"#),
        ];
        check_recipe::<Islet>(
            &cases,
            &[(56, 0), (274, 1), (85, 1)],
            CheckOpts {
                fit: Islet::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    /// The mesh of `kind` in a `size` box with `seed` at a full budget.
    fn mesh(kind: &str, size: [f32; 3], seed: u32) -> stunt_core::world::OpenModelMesh {
        let site = Site {
            size,
            seed,
            budget: 2000,
        };
        build_row(
            "islet",
            toml_row(&format!(r#"{{ kind = "{kind}" }}"#)),
            &site,
        )
        .unwrap()
    }

    #[test]
    fn the_butte_has_a_flat_top() {
        let size = [96.7, 93.8, 85.9];
        let m = mesh("butte", size, 1);
        let top = swatch::DARK_WOOD.0;
        let highest = m
            .triangles
            .iter()
            .zip(&m.corner_colours)
            .filter(|((tri, _), _)| tri.iter().all(|p| p[1] > size[1] - 1e-3))
            .collect::<Vec<_>>();
        assert!(!highest.is_empty(), "no face at the top");
        assert!(
            highest
                .iter()
                .all(|(_, colours)| colours.iter().all(|c| *c == top)),
            "a top face is not the top colour"
        );
    }

    #[test]
    fn the_lighthouse_is_lit_and_the_butte_is_not() {
        let lit = mesh("lighthouse", [14.0, 9.25, 12.0], 1);
        assert_eq!(lit.lamps.len(), 1);
        assert!(lit.triangles.iter().any(|(_, paint)| *paint != 0));
        let dark = mesh("butte", [96.7, 93.8, 85.9], 1);
        assert!(dark.lamps.is_empty());
    }

    #[test]
    fn siblings_differ_by_seed() {
        let size = [43.3, 16.9, 88.7];
        assert_ne!(mesh("prison", size, 0x0212), mesh("prison", size, 0x4003));
    }
}
