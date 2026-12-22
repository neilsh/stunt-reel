//! Low polygon vessels built bow-first in the local box named by each row.

mod common;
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
}

/// An optional fitting a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Feature {
    /// Deck-edge railings.
    Rails,
    /// Battened lug sails on the junk's masts.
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
    const FLOOR: u32 = 60;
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
        }
        m.place(&built, frame);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::solid::{dot, facet};
    use crate::testing::{CheckOpts, check_recipe, recipe_case};
    use stunt_core::world::OpenModelMesh;

    fn cases() -> [(&'static str, &'static str, Colour); 18] {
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

    /// Widths across `across` in ten bins along `along`, from the mesh's vertices.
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
        let mut mins = [f32::INFINITY; 10];
        let mut maxs = [f32::NEG_INFINITY; 10];
        if span <= 0.0 {
            return vec![0.0; 10];
        }
        for (corners, _) in &mesh.triangles {
            for p in corners {
                let t = ((p[along] - lo[along]) / span * 10.0).clamp(0.0, 9.999);
                #[expect(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "clamped to 0..10 first"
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
        let cases = cases().map(|(label, toml, _)| recipe_case(label, toml));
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
            ],
            CheckOpts {
                fit: Vessel::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn the_bow_faces_plus_z() {
        for (label, toml, _) in cases()
            .iter()
            .filter(|(label, row, _)| !row.contains("front =") && !label.contains("carrier"))
        {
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
            if toml.contains("front =") || label.contains("carrier") {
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
        // The fit stretches the model, so the deck under the pad stands near y 2.11 of 6.
        assert!(
            top_of(pink) > 2.15,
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
}
