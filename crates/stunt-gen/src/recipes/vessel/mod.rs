//! Low polygon vessels built bow-first in the local box named by each row.

mod common;
mod craft;
mod hovercraft;
mod naval;
mod sailing;
mod small;
mod working;

use serde::Deserialize;

use crate::parts::body;
use crate::parts::paint::Paint;
use crate::prelude::*;

/// The vessel recipe.
#[derive(Clone, Copy, Debug)]
pub struct Vessel;

/// Which vessel a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A low planing boat with a raked windscreen and open cockpit.
    Speedboat,
    /// A grey-green gunboat with a low stepped bridge, funnel, gun turrets and a mast.
    Gunboat,
    /// A dark junk with raised ends and battened lug sails.
    Junk,
    /// A small open boat with thwarts and oars.
    Rowboat,
    /// A small V-hulled sailboat with a mainsail and optional jib or ketch rig.
    Sailboat,
    /// A two-mast sailing ship with square sails forward and a gaff mainsail aft.
    Brigantine,
    /// A compact working boat with a high cabin and funnel.
    Tugboat,
    /// A passenger riverboat with broad, flat-roofed decks.
    Riverboat,
    /// A cruise ship with stepped passenger decks and a short funnel.
    Liner,
    /// A long cargo ship with a low open deck and aft house.
    Tanker,
    /// A frigate with a low bridge, forward gun, mast and marked helideck.
    Warship,
    /// A low patrol craft with fore and aft guns.
    PatrolBoat,
    /// A surfaced submarine casing and conning tower.
    Submarine,
    /// An aircraft carrier with an offset island.
    Carrier,
    /// A landing hovercraft: a fat black skirt, a cargo deck between side houses, a cab to
    /// starboard and two ducted propellers at the stern.
    Hovercraft,
    /// A submarine's outline painted flat on the water, for a box with no height.
    FlatSub,
    /// A short minesweeper with a lattice mast and a float on a crane arm.
    Minesweeper,
    /// A long low landing craft with an open well and a bow ramp.
    LandingCraft,
    /// A three-masted sailing ship, its sails optional.
    TallShip,
}

/// An optional fitting a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Feature {
    /// Deck-edge railings.
    Rails,
    /// Battened lug sails on the junk's masts, or square sails on a tall ship's yards.
    Sails,
    /// Oars on a rowboat.
    Oars,
    /// A second mast and sail on a sailboat.
    Ketch,
    /// A small foresail ahead of a sailboat's mast.
    Jib,
    /// A four-cornered mainsail on a gaff and boom, with a bowsprit, on a sailboat.
    Gaff,
    /// A marked landing pad on a warship.
    Helideck,
    /// An aircraft-carrier island on the starboard side (`-x`); it stands to port without this.
    StarboardIsland,
    /// Gun mounts on a patrol boat.
    Guns,
    /// A carrier's diagonal landing strip, with its island on an outrigger to starboard.
    AngledDeck,
    /// A carrier's flight deck at about half its height; without it the deck stands lower.
    HighDeck,
    /// A warship's broad three-tier superstructure with a funnel.
    Stepped,
    /// A dark deck forward of a warship's bridge.
    Foredeck,
    /// A blue stripe round a warship's bridge front.
    BridgeBand,
    /// A warship's stepped tower with one tall thin pole.
    TallMast,
    /// A warship's lattice mast with a flat radar plate.
    LatticeMast,
    /// A second, smaller lattice mast aft.
    SecondMast,
    /// A warship's solid tapered mast with cross arms.
    TowerMast,
    /// A red float each side of a patrol boat, with raised gun barrels.
    Buoys,
}

/// What a vessel row says: its kind, paint, optional trim and bow direction, and fittings.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which vessel it is.
    pub kind: Kind,
    /// The hull paint.
    pub paint: Paint,
    /// A second colour, as the kind says.
    pub trim: Option<Paint>,
    /// The side the bow faces; the longer horizontal side when absent.
    #[serde(default)]
    pub front: Option<Side>,
    /// The fittings the row names.
    #[serde(default)]
    pub features: Vec<Feature>,
}

impl Recipe for Vessel {
    const NAME: &'static str = "vessel";
    const FLOOR: u32 = 120;
    const FIT: FitMode = FitMode::Exact;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let (local, frame) = body::heading(site.size, p.front);
        let Ok(b) = Box3::from_size(local) else {
            return;
        };
        let mut budget = site.budget();
        let mut built = Model::new();
        match p.kind {
            Kind::Speedboat => small::speedboat(p, b, &mut budget, &mut built),
            Kind::Rowboat => small::rowboat(p, b, &mut budget, &mut built),
            Kind::Gunboat => naval::gunboat(p, b, &mut budget, &mut built),
            Kind::Junk => sailing::junk(p, b, &mut budget, &mut built),
            Kind::Sailboat => sailing::sailboat(p, b, &mut budget, &mut built),
            Kind::Brigantine => sailing::brigantine(p, b, &mut budget, &mut built),
            Kind::Tugboat => working::tugboat(p, b, &mut budget, &mut built),
            Kind::Riverboat => working::riverboat(p, b, &mut budget, &mut built),
            Kind::Liner => working::liner(p, b, &mut budget, &mut built),
            Kind::Tanker => working::tanker(p, b, &mut budget, &mut built),
            Kind::Warship => naval::warship(p, b, &mut budget, &mut built),
            Kind::PatrolBoat => naval::patrol_boat(p, b, &mut budget, &mut built),
            Kind::Submarine => naval::submarine(p, b, &mut budget, &mut built),
            Kind::Carrier => naval::carrier(p, b, &mut budget, &mut built),
            Kind::Hovercraft => hovercraft::hovercraft(p, b, &mut budget, &mut built),
            Kind::FlatSub => naval::flat_sub(p, b, &mut budget, &mut built),
            Kind::Minesweeper => craft::minesweeper(p, b, &mut budget, &mut built),
            Kind::LandingCraft => craft::landing_craft(p, b, &mut budget, &mut built),
            Kind::TallShip => sailing::tall_ship(p, b, &mut budget, &mut built),
        }
        m.place(&built, frame);
    }

    fn check(p: &Params) -> Result<(), RecipeError> {
        let mut seen: Vec<Feature> = Vec::new();
        for &feature in &p.features {
            if seen.contains(&feature) {
                return Err(RecipeError::invalid("a feature is given twice"));
            }
            seen.push(feature);
            if !feature.kinds().contains(&p.kind) {
                return Err(RecipeError::invalid(format!(
                    "the vessel's {feature:?} feature does not belong on a {:?}",
                    p.kind
                )));
            }
        }
        if seen.contains(&Feature::AngledDeck) && !seen.contains(&Feature::StarboardIsland) {
            return Err(RecipeError::invalid("angled_deck needs starboard_island"));
        }
        if seen.contains(&Feature::AngledDeck) && seen.contains(&Feature::HighDeck) {
            return Err(RecipeError::invalid("angled_deck has its own deck height"));
        }
        let towers = [Feature::TallMast, Feature::LatticeMast, Feature::TowerMast];
        if towers.iter().filter(|f| seen.contains(f)).count() > 1 {
            return Err(RecipeError::invalid("a warship has one main mast"));
        }
        if seen.contains(&Feature::SecondMast) && !seen.contains(&Feature::LatticeMast) {
            return Err(RecipeError::invalid("second_mast needs lattice_mast"));
        }
        Ok(())
    }
}

impl Feature {
    /// The kinds that draw this fitting.
    const fn kinds(self) -> &'static [Kind] {
        match self {
            Self::Rails => &[Kind::Gunboat],
            Self::Sails => &[Kind::Junk, Kind::TallShip],
            Self::Oars => &[Kind::Rowboat],
            Self::Ketch | Self::Jib | Self::Gaff => &[Kind::Sailboat],
            Self::Helideck
            | Self::Stepped
            | Self::Foredeck
            | Self::BridgeBand
            | Self::TallMast
            | Self::LatticeMast
            | Self::SecondMast
            | Self::TowerMast => &[Kind::Warship],
            Self::StarboardIsland | Self::AngledDeck | Self::HighDeck => &[Kind::Carrier],
            Self::Guns | Self::Buoys => &[Kind::PatrolBoat],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::solid::{dot, facet};
    use crate::testing::{CheckOpts, RecipeCase, RowSite, check_recipe, check_rows, recipe_case};
    use stunt_core::world::OpenModelMesh;

    fn cases() -> [(&'static str, &'static str, Colour); 32] {
        [
            (
                "carrier",
                r#"{ kind = "carrier", paint = "mauve" }"#,
                Paint::Mauve.colour(),
            ),
            (
                "submarine",
                r#"{ kind = "submarine", paint = "navy_grey" }"#,
                Paint::NavyGrey.colour(),
            ),
            (
                "warship",
                r#"{ kind = "warship", paint = "navy_grey", features = ["helideck"] }"#,
                Paint::NavyGrey.colour(),
            ),
            (
                "gunboat",
                r#"{ kind = "gunboat", paint = "sage", trim = "grey", features = ["rails"] }"#,
                Paint::Sage.colour(),
            ),
            (
                "carrier band",
                r#"{ kind = "carrier", paint = "navy_grey", trim = "blue", features = ["starboard_island"] }"#,
                Paint::NavyGrey.colour(),
            ),
            (
                "junk",
                r#"{ kind = "junk", paint = "olive", trim = "tan", features = ["sails"] }"#,
                Paint::Olive.colour(),
            ),
            (
                "tanker",
                r#"{ kind = "tanker", paint = "dark_red", trim = "white", front = "e" }"#,
                Paint::DarkRed.colour(),
            ),
            (
                "riverboat",
                r#"{ kind = "riverboat", paint = "white", trim = "navy_grey" }"#,
                Paint::White.colour(),
            ),
            (
                "brigantine",
                r#"{ kind = "brigantine", paint = "wood", trim = "dark_red" }"#,
                Paint::Wood.colour(),
            ),
            (
                "rowboat",
                r#"{ kind = "rowboat", paint = "olive", features = ["oars"] }"#,
                Paint::Olive.colour(),
            ),
            (
                "sailboat gaff",
                r#"{ kind = "sailboat", paint = "red", trim = "tan", features = ["jib", "gaff"] }"#,
                Paint::Red.colour(),
            ),
            (
                "sailboat single",
                r#"{ kind = "sailboat", paint = "red", trim = "tan" }"#,
                Paint::Red.colour(),
            ),
            (
                "sailboat tall",
                r#"{ kind = "sailboat", paint = "grey" }"#,
                Paint::Grey.colour(),
            ),
            (
                "sailboat ketch",
                r#"{ kind = "sailboat", paint = "blue", features = ["ketch"] }"#,
                Paint::Blue.colour(),
            ),
            (
                "speedboat red",
                r#"{ kind = "speedboat", paint = "dark_red" }"#,
                Paint::DarkRed.colour().darker(0.3),
            ),
            (
                "tugboat",
                r#"{ kind = "tugboat", paint = "olive", trim = "red" }"#,
                Paint::Olive.colour(),
            ),
            (
                "patrol boat",
                r#"{ kind = "patrol_boat", paint = "navy_grey", trim = "green", features = ["guns"] }"#,
                Paint::NavyGrey.colour(),
            ),
            (
                "liner",
                r#"{ kind = "liner", paint = "white", trim = "dark_red" }"#,
                Paint::White.colour(),
            ),
            (
                "carrier angled",
                r#"{ kind = "carrier", paint = "slate", trim = "navy_grey", features = ["starboard_island", "angled_deck"] }"#,
                Paint::Slate.colour(),
            ),
            (
                "hovercraft",
                r#"{ kind = "hovercraft", paint = "grey", trim = "navy_grey" }"#,
                Paint::Grey.colour(),
            ),
            (
                "warship stepped",
                r#"{ kind = "warship", paint = "grey", trim = "tan", features = ["stepped"] }"#,
                Paint::Grey.colour(),
            ),
            (
                "warship tall mast",
                r#"{ kind = "warship", paint = "grey", trim = "tan", features = ["tall_mast"] }"#,
                Paint::Grey.colour(),
            ),
            (
                "warship two masts",
                r#"{ kind = "warship", paint = "navy_grey", features = ["foredeck", "lattice_mast", "second_mast"] }"#,
                Paint::NavyGrey.colour(),
            ),
            (
                "warship band helideck",
                r#"{ kind = "warship", paint = "navy_grey", features = ["foredeck", "bridge_band", "lattice_mast", "helideck"] }"#,
                Paint::NavyGrey.colour(),
            ),
            (
                "warship tower",
                r#"{ kind = "warship", paint = "navy_grey", features = ["foredeck", "tower_mast"] }"#,
                Paint::NavyGrey.colour(),
            ),
            (
                "warship band",
                r#"{ kind = "warship", paint = "navy_grey", features = ["foredeck", "bridge_band", "lattice_mast"] }"#,
                Paint::NavyGrey.colour(),
            ),
            (
                "landing craft",
                r#"{ kind = "landing_craft", paint = "grey" }"#,
                Paint::Grey.colour(),
            ),
            (
                "minesweeper",
                r#"{ kind = "minesweeper", paint = "grey", trim = "blue" }"#,
                Paint::Grey.colour(),
            ),
            (
                "patrol buoys",
                r#"{ kind = "patrol_boat", paint = "slate", trim = "olive", features = ["buoys"] }"#,
                Paint::Slate.colour(),
            ),
            (
                "tall ship",
                r#"{ kind = "tall_ship", paint = "navy_grey", trim = "ochre" }"#,
                Paint::NavyGrey.colour(),
            ),
            (
                "tall ship sails",
                r#"{ kind = "tall_ship", paint = "navy_grey", trim = "ochre", features = ["sails"] }"#,
                Paint::NavyGrey.colour(),
            ),
            (
                "tall ship khaki",
                r#"{ kind = "tall_ship", paint = "khaki", trim = "brown" }"#,
                Paint::Khaki.colour(),
            ),
        ]
    }

    /// Builds `p` at `size` into a finished mesh.
    fn mesh_for(p: &Params, size: [f32; 3]) -> OpenModelMesh {
        let site = Site {
            size,
            seed: 0,
            budget: 2500,
        };
        let mut m = Model::new();
        Vessel::build(p, &site, &mut m);
        m.finish_with(size, Vessel::FIT)
    }

    /// Widths across `across` in fifty bins along `along`, from the mesh's vertices.
    fn width_profile(mesh: &OpenModelMesh, along: usize, across: usize) -> Vec<f32> {
        let mut lo = [f32::INFINITY; 3];
        let mut hi = [f32::NEG_INFINITY; 3];
        for (corners, _) in &mesh.triangles {
            for p in corners {
                for axis in 0..3 {
                    lo[axis] = lo[axis].min(p[axis]);
                    hi[axis] = hi[axis].max(p[axis]);
                }
            }
        }
        let span = hi[along] - lo[along];
        let mut mins = [f32::INFINITY; 50];
        let mut maxs = [f32::NEG_INFINITY; 50];
        if span <= 0.0 {
            return vec![0.0; 50];
        }
        for (corners, _) in &mesh.triangles {
            for p in corners {
                let t = ((p[along] - lo[along]) / span * 50.0).clamp(0.0, 49.99);
                #[expect(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "clamped to 0..50 first"
                )]
                let bin = t as usize;
                mins[bin] = mins[bin].min(p[across]);
                maxs[bin] = maxs[bin].max(p[across]);
            }
        }
        mins.iter()
            .zip(&maxs)
            .map(|(&a, &b)| if b >= a { b - a } else { 0.0 })
            .collect()
    }

    #[test]
    fn every_vessel_row_fills_its_box_within_its_budget() {
        // Their hull or radii in metres need their rows' real boxes.
        let real: [(&str, RowSite); 3] = [
            ("speedboat red", ([1.04, 0.59, 4.20], (61, 0))),
            ("carrier angled", ([45.46, 34.60, 190.28], (229, 0))),
            ("minesweeper", ([9.68, 7.13, 21.72], (451, 0))),
        ];
        let sites = real.map(|(_, site)| [site]);
        let rows = [0, 1, 2].map(|k| {
            let (name, toml, _) = cases()
                .into_iter()
                .find(|(name, ..)| *name == real[k].0)
                .expect("a listed case");
            (recipe_case(name, toml), &sites[k][..])
        });
        let opts = CheckOpts {
            fit: Vessel::FIT,
            closed_solids: false,
            allow_empty: false,
        };
        check_rows::<Vessel>(&rows, opts);
        let cases: Vec<_> = cases()
            .into_iter()
            .filter(|(name, ..)| real.iter().all(|(own, _)| own != name))
            .map(|(label, toml, _)| recipe_case(label, toml))
            .collect();
        check_recipe::<Vessel>(
            &cases,
            &[
                (67, 0),
                (1068, 0),
                (48, 0),
                (244, 0),
                (76, 0),
                (69, 0),
                (88, 0),
                (209, 0),
                (137, 0),
                (68, 0),
                (52, 0),
                (50, 0),
                (50, 0),
                (61, 0),
                (178, 0),
                (365, 0),
                (95, 0),
                (174, 0),
                (214, 0),
                (543, 0),
                (451, 0),
                (360, 0),
                (184, 0),
                (168, 0),
                (121, 0),
                (144, 0),
            ],
            opts,
        );
    }

    #[test]
    fn the_bow_faces_plus_z() {
        for (label, toml, _) in cases().iter().filter(|(label, row, _)| {
            !row.contains("front =")
                && !label.contains("carrier")
                && !["hovercraft", "landing craft"].contains(label)
        }) {
            let params: Params = recipe_case(label, toml).params;
            let mesh = mesh_for(&params, [4.0, 6.0, 16.0]);
            let widths = width_profile(&mesh, 2, 0);
            let stern = widths.first().copied().unwrap_or_default();
            let bow = widths.last().copied().unwrap_or_default();
            assert!(
                bow < stern,
                "{label}: bow is not narrower than the stern: {widths:?}"
            );
        }
    }

    #[test]
    fn front_e_turns_the_bow_to_plus_x() {
        for (label, toml, _) in cases() {
            if toml.contains("front =")
                || label.contains("carrier")
                || ["hovercraft", "landing craft"].contains(&label)
            {
                continue;
            }
            let mut params: Params = recipe_case(label, toml).params;
            params.front = Some(Side::E);
            let mesh = mesh_for(&params, [16.0, 6.0, 4.0]);
            let widths = width_profile(&mesh, 0, 2);
            assert!(
                widths.last().copied().unwrap_or_default()
                    < widths.first().copied().unwrap_or_default(),
                "{label}: with front e, +x is not the narrow bow: {widths:?}"
            );
        }
    }

    #[test]
    fn the_tanker_bow_faces_plus_x() {
        let mut params: Params = recipe_case(
            "tanker",
            r#"{ kind = "tanker", paint = "dark_red", trim = "white", front = "e" }"#,
        )
        .params;
        params.front = Some(Side::E);
        let mesh = mesh_for(&params, [16.0, 6.0, 4.0]);
        let widths = width_profile(&mesh, 0, 2);
        assert!(
            widths.last().copied().unwrap_or_default()
                < widths.first().copied().unwrap_or_default(),
            "the east-facing bow is not the narrow +x end: {widths:?}"
        );
    }

    #[test]
    fn the_hull_is_narrower_at_the_keel_than_the_deck() {
        for (label, toml, hull) in cases() {
            // Their keels are flat plates as wide as most of the deck.
            if ["hovercraft", "landing craft"].contains(&label) {
                continue;
            }
            let params: Params = recipe_case(label, toml).params;
            let mesh = mesh_for(&params, [4.0, 6.0, 16.0]);
            let points: Vec<[f32; 3]> = mesh
                .triangles
                .iter()
                .zip(&mesh.corner_colours)
                .filter(|(_, colours)| colours.first().copied().unwrap_or_default() == hull.0)
                .flat_map(|((corners, _), _)| corners.iter().copied())
                .collect();
            let keel = points.iter().map(|p| p[1]).fold(f32::INFINITY, f32::min);
            let width = |top: f32| {
                let (lo, hi) = points
                    .iter()
                    .filter(|p| p[1] <= top)
                    .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), p| {
                        (lo.min(p[0]), hi.max(p[0]))
                    });
                hi - lo
            };
            assert!(
                width(keel + 1e-3) < width(f32::INFINITY),
                "{label}: the keel is as wide as the deck"
            );
        }
    }

    /// The corners of `mesh`'s triangles in `colour`.
    fn corners_of(mesh: &OpenModelMesh, colour: Colour) -> Vec<[f32; 3]> {
        mesh.triangles
            .iter()
            .zip(&mesh.corner_colours)
            .filter(|(_, colours)| colours.iter().all(|c| *c == colour.0))
            .flat_map(|((corners, _), _)| corners.iter().copied())
            .collect()
    }

    #[test]
    fn the_hovercraft_skirt_touches_the_floor() {
        let params: Params = recipe_case("hovercraft", cases()[19].1).params;
        let mesh = mesh_for(&params, [4.0, 2.0, 8.0]);
        let floor: Vec<[f32; 3]> = corners_of(&mesh, swatch::BLACK)
            .into_iter()
            .filter(|p| p[1] < 1e-3)
            .collect();
        for (axis, reach) in [(0, 1.5), (2, 3.0)] {
            assert!(floor.iter().any(|p| p[axis] > reach), "axis {axis}");
            assert!(floor.iter().any(|p| p[axis] < -reach), "axis {axis}");
        }
    }

    #[test]
    fn the_angled_deck_strip_runs_diagonally() {
        let params: Params = recipe_case("carrier angled", cases()[18].1).params;
        let mesh = mesh_for(&params, [40.0, 30.0, 190.0]);
        let strip = corners_of(&mesh, swatch::YELLOW);
        let end =
            |pick: fn(f32, f32) -> f32, seed: f32| strip.iter().map(|p| p[2]).fold(seed, pick);
        let (stern, bow) = (
            end(f32::min, f32::INFINITY),
            end(f32::max, f32::NEG_INFINITY),
        );
        let x_near = |z: f32| {
            let near: Vec<f32> = strip
                .iter()
                .filter(|p| (p[2] - z).abs() < 1.0)
                .map(|p| p[0])
                .collect();
            near.iter().sum::<f32>() / f32::from(u16::try_from(near.len()).unwrap_or(1))
        };
        assert!(
            x_near(bow) - x_near(stern) > 0.3 * 40.0,
            "the strip does not cross to port: {} to {}",
            x_near(stern),
            x_near(bow)
        );
    }

    #[test]
    fn the_flat_sub_is_flat_and_drawn_from_above() {
        let case = RecipeCase {
            label: "flat sub",
            params: recipe_case::<Params>(
                "flat sub",
                r#"{ kind = "flat_sub", paint = "black", trim = "navy_grey" }"#,
            )
            .params,
            toml: r#"{ kind = "flat_sub", paint = "black", trim = "navy_grey" }"#,
            flat: true,
        };
        let mesh = mesh_for(&case.params, [16.0, 0.0, 2.4]);
        check_recipe::<Vessel>(
            &[case],
            &[(138, 0)],
            CheckOpts {
                fit: Vessel::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
        let mut span = [0.0f32; 2];
        for ([a, b, c], _) in &mesh.triangles {
            assert!(a[1] == 0.0 && b[1] == 0.0 && c[1] == 0.0, "off the water");
            assert!(facet([*a, *b, *c])[1] > 0.0, "a face points down");
            for p in [a, b, c] {
                span = [span[0].max(p[0].abs()), span[1].max(p[2].abs())];
            }
        }
        assert!(span[0] > 3.0 * span[1], "the long side is not x: {span:?}");
    }

    /// The finished mesh of the case named `label`, in `size`.
    fn case_mesh(label: &str, size: [f32; 3]) -> OpenModelMesh {
        let (name, toml, _) = cases()
            .into_iter()
            .find(|(name, ..)| *name == label)
            .unwrap_or_else(|| panic!("no case {label}"));
        mesh_for(&recipe_case::<Params>(name, toml).params, size)
    }

    /// The least and greatest value on `axis` of `points`.
    fn extent(points: &[[f32; 3]], axis: usize) -> [f32; 2] {
        assert!(!points.is_empty(), "no corners to measure");
        points
            .iter()
            .fold([f32::INFINITY, f32::NEG_INFINITY], |[lo, hi], p| {
                [lo.min(p[axis]), hi.max(p[axis])]
            })
    }

    #[test]
    fn the_landing_craft_ramp_is_at_the_bow() {
        let mesh = case_mesh("landing craft", [4.0, 2.0, 12.0]);
        let ramp = corners_of(&mesh, swatch::GREY.darker(0.2));
        assert!(extent(&ramp, 2)[0] > 3.99, "ramp: {:?}", extent(&ramp, 2));
        let window = corners_of(&mesh, swatch::GLASS);
        assert!(
            extent(&window, 2)[1] < -2.0,
            "cabin: {:?}",
            extent(&window, 2)
        );
        assert!(extent(&window, 0)[1] < 0.0, "the cabin is not to starboard");
    }

    #[test]
    fn the_minesweeper_arm_reaches_past_the_hull() {
        let mesh = case_mesh("minesweeper", [10.0, 7.0, 22.0]);
        let arm = corners_of(&mesh, swatch::OCHRE);
        let hull = corners_of(&mesh, swatch::GREY);
        assert!(extent(&arm, 0)[0] < extent(&hull, 0)[0] - 1.0);
    }

    #[test]
    fn a_bare_tall_ship_has_yards_and_no_sails() {
        let bare = case_mesh("tall ship", [16.0, 24.0, 35.0]);
        assert!(corners_of(&bare, swatch::WHITE).is_empty(), "a sail");
        let yards = corners_of(&bare, swatch::DARK_WOOD);
        let [lo, hi] = extent(&yards, 0);
        assert!(hi - lo > 14.0, "the yards span {}", hi - lo);
        let sails = case_mesh("tall ship sails", [16.0, 24.0, 35.0]);
        assert!(!corners_of(&sails, swatch::WHITE).is_empty(), "no sail");
    }

    #[test]
    fn a_warship_without_features_is_unchanged() {
        // Figures of the mesh as 0x3E25 draws without its fittings.
        for (features, tris, want) in [
            ("[]", 114, [-2.801_600_2, 818.119_2, 885.041_6]),
            ("['helideck']", 130, [-2.801_602_3, 914.990_4, 662.321_6]),
        ] {
            let toml =
                format!("{{ kind = 'warship', paint = 'navy_grey', features = {features} }}");
            let value = crate::testing::toml_row(&toml);
            let params = Params::deserialize(value).expect("row");
            let mesh = mesh_for(&params, [4.0, 6.0, 16.0]);
            assert_eq!(mesh.triangles.len(), tris, "{features}");
            let mut sums = [0.0f64; 3];
            for (corners, _) in &mesh.triangles {
                for p in corners {
                    for (sum, v) in sums.iter_mut().zip(p) {
                        *sum += f64::from(*v);
                    }
                }
            }
            for (got, want) in sums.iter().zip(want) {
                assert!((got - want).abs() < 0.01, "{features}: {sums:?}");
            }
        }
    }

    #[test]
    fn round_vessel_parts_are_gouraud_shaded() {
        // The tall ship's masts, the buoys and the red band round the hovercraft's fan ducts.
        for (label, colour) in [
            ("tall ship", swatch::WOOD),
            ("patrol buoys", swatch::RED),
            ("hovercraft", swatch::RED),
        ] {
            let mesh = case_mesh(label, [8.0, 8.0, 16.0]);
            let smooth = mesh
                .corner_normals
                .iter()
                .zip(&mesh.corner_colours)
                .filter(|(_, colours)| colours.iter().all(|c| *c == colour.0))
                .any(|([a, b, c], _)| {
                    let far = |p: &[f32; 3]| p.iter().zip(a).any(|(u, v)| (u - v).abs() > 1e-3);
                    far(b) || far(c)
                });
            assert!(smooth, "{label}: its round parts are flat shaded");
        }
    }

    #[test]
    fn a_feature_a_vessel_kind_does_not_use_is_rejected() {
        let check = |toml: &'static str| Vessel::check(&recipe_case::<Params>("row", toml).params);
        for (label, toml, _) in cases() {
            assert!(check(toml).is_ok(), "{label}");
        }
        for toml in [
            r#"{ kind = "tanker", paint = "grey", features = ["sails"] }"#,
            r#"{ kind = "warship", paint = "grey", features = ["angled_deck"] }"#,
            r#"{ kind = "carrier", paint = "grey", features = ["angled_deck"] }"#,
            r#"{ kind = "junk", paint = "grey", features = ["sails", "sails"] }"#,
            r#"{ kind = "gunboat", paint = "grey", features = ["stepped"] }"#,
            r#"{ kind = "warship", paint = "grey", features = ["buoys"] }"#,
            r#"{ kind = "warship", paint = "grey", features = ["tall_mast", "tower_mast"] }"#,
            r#"{ kind = "warship", paint = "grey", features = ["lattice_mast", "tall_mast"] }"#,
            r#"{ kind = "warship", paint = "grey", features = ["second_mast"] }"#,
            r#"{ kind = "warship", paint = "grey", features = ["lattice_mast", "tower_mast"] }"#,
        ] {
            assert!(check(toml).is_err(), "{toml}");
        }
        // A tanker takes no feature at all.
        for feature in [
            "rails",
            "sails",
            "oars",
            "ketch",
            "jib",
            "gaff",
            "helideck",
            "starboard_island",
            "angled_deck",
            "high_deck",
            "stepped",
            "foredeck",
            "bridge_band",
            "tall_mast",
            "lattice_mast",
            "second_mast",
            "tower_mast",
            "guns",
            "buoys",
        ] {
            let toml = format!("{{ kind = 'tanker', paint = 'grey', features = ['{feature}'] }}");
            let value = crate::testing::toml_row(&toml);
            let params = Params::deserialize(value).expect("row");
            assert!(Vessel::check(&params).is_err(), "{feature}");
        }
    }

    #[test]
    fn the_helideck_marking_shows_from_above() {
        let params: Params = recipe_case("warship", cases()[2].1).params;
        let mesh = mesh_for(&params, [4.0, 6.0, 16.0]);
        let pink = swatch::RED.lighter(0.5).0;
        let top_of = |want: [u8; 3]| {
            mesh.triangles
                .iter()
                .zip(&mesh.corner_colours)
                .filter(|(_, colours)| colours.first().copied().unwrap_or_default() == want)
                .flat_map(|((corners, _), _)| corners.iter().map(|p| p[1]))
                .fold(f32::NEG_INFINITY, f32::max)
        };
        // The hull's top under the pad stands near y 2.0 of 6.
        assert!(
            top_of(pink) > 1.95,
            "the marking is buried: {}",
            top_of(pink)
        );
    }

    #[test]
    fn sails_show_from_both_sides() {
        let params: Params = recipe_case(
            "junk",
            r#"{ kind = "junk", paint = "olive", trim = "tan", features = ["sails"] }"#,
        )
        .params;
        let mesh = mesh_for(&params, [4.0, 6.0, 16.0]);
        let sail_colour = swatch::BLUE.lighter(0.45).0;
        let (mut plus, mut minus) = (false, false);
        for ((corners, _), colours) in mesh.triangles.iter().zip(&mesh.corner_colours) {
            if colours.first().copied().unwrap_or_default() != sail_colour {
                continue;
            }
            let normal = facet(*corners);
            plus |= normal[0] > 0.0;
            minus |= normal[0] < 0.0;
        }
        assert!(plus && minus, "sails must be visible from both sides");
    }

    #[test]
    fn the_carrier_island_sits_to_port() {
        let params: Params = recipe_case("carrier", cases()[0].1).params;
        let mesh = mesh_for(&params, [4.0, 6.0, 16.0]);
        let island_colour = swatch::WHITE.darker(0.1).0;
        let mut min_x = f32::INFINITY;
        let mut max_x = f32::NEG_INFINITY;
        for ((corners, _), colours) in mesh.triangles.iter().zip(&mesh.corner_colours) {
            if colours.first().copied().unwrap_or_default() != island_colour {
                continue;
            }
            for point in corners {
                min_x = min_x.min(point[0]);
                max_x = max_x.max(point[0]);
            }
        }
        assert!(
            min_x > 0.0,
            "carrier island is not on port: {min_x}..{max_x}"
        );
    }

    #[test]
    fn the_blue_band_carrier_island_sits_to_starboard() {
        let params: Params = recipe_case("carrier band", cases()[4].1).params;
        let mesh = mesh_for(&params, [4.0, 6.0, 16.0]);
        let island_colour = swatch::WHITE.darker(0.1).0;
        let mut max_x = f32::NEG_INFINITY;
        for ((corners, _), colours) in mesh.triangles.iter().zip(&mesh.corner_colours) {
            if colours.first().copied().unwrap_or_default() != island_colour {
                continue;
            }
            for point in corners {
                max_x = max_x.max(point[0]);
            }
        }
        assert!(
            max_x < 0.0,
            "carrier island is not on starboard: max x {max_x}"
        );
    }

    #[test]
    fn the_submarine_stays_above_the_waterline() {
        let params: Params = recipe_case("submarine", cases()[1].1).params;
        let mesh = mesh_for(&params, [4.0, 6.0, 16.0]);
        let bottom = mesh
            .triangles
            .iter()
            .flat_map(|(corners, _)| corners.iter())
            .map(|point| point[1])
            .fold(f32::INFINITY, f32::min);
        assert!(
            bottom >= -1e-4,
            "submarine goes below the waterline: {bottom}"
        );
    }

    #[test]
    fn no_level_face_is_water_blue() {
        for (label, toml, _) in cases() {
            let params: Params = recipe_case(label, toml).params;
            let mesh = mesh_for(&params, [4.0, 6.0, 16.0]);
            for ((corners, _), colours) in mesh.triangles.iter().zip(&mesh.corner_colours) {
                let normal = facet(*corners);
                let upward = normal[1] > 0.0 && normal[1] * normal[1] > 0.5 * dot(normal, normal);
                if !upward {
                    continue;
                }
                let [r, g, b] = colours.first().copied().unwrap_or_default();
                let (r, g, b) = (i32::from(r), i32::from(g), i32::from(b));
                assert!(
                    !(b > r + 30 && b > g),
                    "{label}: level face colour [{r}, {g}, {b}] is water blue"
                );
            }
        }
    }

    #[test]
    fn the_carrier_deck_has_no_underside_and_stands_where_aircraft_park() {
        let size = [30.0, 20.0, 100.0];
        // Aircraft in the game's films rest at 0.47 of `0x3E04`'s height and 0.51 to 0.52 of
        // `0x3E50`'s.
        for (params, paint, park) in [
            (
                r#"{ kind = "carrier", paint = "mauve" }"#,
                Paint::Mauve,
                0.47,
            ),
            (
                r#"{ kind = "carrier", paint = "navy_grey", trim = "blue", features = ["starboard_island", "high_deck"] }"#,
                Paint::NavyGrey,
                0.515,
            ),
        ] {
            let row = crate::testing::toml_row(params);
            let site = Site {
                size,
                seed: 0,
                budget: 2000,
            };
            let m = build_row("vessel", row, &site).expect("carrier builds");
            let deck = paint.colour().darker(0.06).0;
            let mut top = f32::NEG_INFINITY;
            for ((tri, _), colours) in m.triangles.iter().zip(&m.corner_colours) {
                if colours.iter().all(|c| *c == deck) {
                    assert!(facet(*tri)[1] > -1e-6, "a deck face looks down: {tri:?}");
                    top = tri.iter().map(|p| p[1]).fold(top, f32::max);
                }
            }
            let share = top / size[1];
            assert!(
                (share - park).abs() < 0.008,
                "deck top at {share}, not {park}"
            );
        }
    }
}
