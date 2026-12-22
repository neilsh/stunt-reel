//! The bin recipe (#2576): an octagonal bin with a dark flat lid and a crate sign, a red drum
//! with two pale hoops, and a grey street bin with a sloped hood (#2362).
//!
//! The trash can reuses the masses design's existing signage helper and preserves the authored
//! proportions and colours.

use serde::Deserialize;

use crate::parts::symbol::Symbol;
use crate::parts::wall::Plan;
use crate::prelude::*;
use crate::recipes::building::{
    BuildingParams, MASSES, MASSES_FLOOR, Mass, build_masses, check_up_to,
};
use crate::solid::{BottomCap, PrismSpec, SideShading, prism, taper_box};

/// The bin recipe.
#[derive(Clone, Copy, Debug)]
pub struct Bin;

/// Which bin a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A small octagonal tan bin with a dark lid and a crate sign.
    TrashCan,
    /// A red drum with two pale hoops.
    Drum,
    /// A grey street bin with a sloped hood and a dark opening facing `+z`.
    HoodedBin,
}

/// What a bin row says.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which bin it is.
    pub kind: Kind,
    /// The side a trash can's sign faces; `+z` when absent.
    #[serde(default)]
    pub front: Option<Side>,
}

impl Recipe for Bin {
    const NAME: &'static str = "bin";
    const FLOOR: u32 = MASSES_FLOOR;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        match p.kind {
            Kind::TrashCan => build_masses(&design(p.front.unwrap_or(Side::N)), site, m),
            Kind::Drum => drum(site, m),
            Kind::HoodedBin => hooded_bin(site, m),
        }
    }

    fn check(p: &Params) -> Result<(), RecipeError> {
        match p.kind {
            Kind::TrashCan => {
                check_up_to(&design(p.front.unwrap_or(Side::N)), MASSES).map_err(RecipeError::from)
            }
            Kind::Drum | Kind::HoodedBin => Ok(()),
        }
    }
}

/// The design of a trash can facing `front`.
fn design(front: Side) -> BuildingParams {
    trash_can(front)
}

/// A red drum with two pale hoops.
fn drum(site: &Site, m: &mut Model) {
    let Ok(bounds) = site.box3() else {
        return;
    };
    let mut budget = site.budget();
    let centre = bounds.center();
    let size = bounds.size();
    let low = bounds.min()[1];
    let height = size[1];
    let half_width = 0.5 * size[0];
    let half_depth = 0.5 * size[2];
    let bands = [
        (0.00, 0.18, swatch::RED),
        (0.18, 0.24, swatch::WALL),
        (0.24, 0.76, swatch::RED),
        (0.76, 0.82, swatch::WALL),
        (0.82, 0.98, swatch::RED),
    ];
    for (index, &(y0, y1, colour)) in bands.iter().enumerate() {
        let Ok(band) = Box3::from_min_max(
            [
                centre[0] - half_width,
                low + y0 * height,
                centre[2] - half_depth,
            ],
            [
                centre[0] + half_width,
                low + y1 * height,
                centre[2] + half_depth,
            ],
        ) else {
            continue;
        };
        let solid = prism(PrismSpec {
            sides: 12,
            top_radius: 1.0,
            phase_radians: std::f32::consts::PI / 12.0,
            side_shading: SideShading::Faceted,
            bottom_cap: if index == 0 {
                BottomCap::Capped
            } else {
                BottomCap::Open
            },
        })
        .fit_box(band);
        let mut child = Model::new();
        child.add(solid, colour, Look::Flat);
        m.try_add(&mut budget, child);
    }
    let Ok(lid_box) = Box3::from_min_max(
        [
            centre[0] - 0.92 * half_width,
            low + 0.98 * height,
            centre[2] - 0.92 * half_depth,
        ],
        [
            centre[0] + 0.92 * half_width,
            low + 1.00 * height,
            centre[2] + 0.92 * half_depth,
        ],
    ) else {
        return;
    };
    let lid = prism(PrismSpec {
        sides: 12,
        top_radius: 1.0,
        phase_radians: std::f32::consts::PI / 12.0,
        side_shading: SideShading::Faceted,
        bottom_cap: BottomCap::Open,
    })
    .fit_box(lid_box);
    let mut child = Model::new();
    child.add(lid, swatch::DARK_RED, Look::Flat);
    m.try_add(&mut budget, child);
    // Below one prism's triangles, keep a recognisable ten-triangle box so the model still
    // fills its box at the floor.
    if m.bounds().is_none() {
        let mut child = Model::new();
        child.add(
            taper_box([0.0; 4], false).fit_box(bounds),
            swatch::RED,
            Look::Flat,
        );
        m.try_add(&mut budget, child);
    }
}

/// A grey street bin: a square body on a dark plinth under a collar and a sloped hood with a
/// dark opening on its `+z` slope.
fn hooded_bin(site: &Site, m: &mut Model) {
    let Ok(bounds) = site.box3() else {
        return;
    };
    let mut budget = site.budget();
    let size = bounds.size();
    let at = |x: f32, y: f32, z: f32| [x * size[0], y * size[1], z * size[2]];
    let block = |lo: [f32; 3], hi: [f32; 3], colour: Colour| {
        let mut model = Model::new();
        if let Ok(b) = Box3::try_new(at(lo[0], lo[1], lo[2]), at(hi[0], hi[1], hi[2])) {
            model.add(Solid::box_(b), colour, Look::Flat);
        }
        model
    };
    // A slice of the hood from `x[0]` to `x[1]`, its side outline given as `[y, z]` shares.
    let slice = |x: [f32; 2], outline: &[[f32; 2]], colour: Colour| {
        let mut model = Model::new();
        let points: Vec<[f32; 2]> = outline
            .iter()
            .map(|&[y, z]| [y * size[1], z * size[2]])
            .collect();
        if let Ok(profile) = Profile::poly(&points)
            && let Ok(solid) = Solid::extrude(
                &profile,
                Axis::X,
                x[0] * size[0]..x[1] * size[0],
                Caps::Both,
            )
        {
            model.add(solid, colour, Look::Flat);
        }
        model
    };

    m.try_add(
        &mut budget,
        block([-0.46, 0.05, -0.46], [0.46, 0.66, 0.46], swatch::GREY),
    );
    m.try_add(
        &mut budget,
        block([-0.5, 0.0, -0.5], [0.5, 0.05, 0.5], swatch::NAVY_GREY),
    );
    // The cheeks stand proud of the middle's sloped front, which holds the dark opening.
    let outline = |lip: f32| {
        [
            [0.70, -0.48],
            [0.90, -0.48],
            [1.00, -0.22],
            [0.96, 0.08],
            [0.90, 0.30 + lip],
            [0.70, 0.48 + lip],
        ]
    };
    let mut hood = slice([-0.48, -0.36], &outline(0.02), swatch::CHROME);
    hood.push(slice([-0.36, 0.36], &outline(0.0), swatch::CHROME));
    hood.push(slice([0.36, 0.48], &outline(0.02), swatch::CHROME));
    m.try_add(&mut budget, hood);
    let opening = [[0.73, 0.433], [0.87, 0.307], [0.87, 0.337], [0.73, 0.463]];
    m.try_add(&mut budget, slice([-0.36, 0.36], &opening, swatch::BLACK));
    m.try_add(
        &mut budget,
        block([-0.5, 0.66, -0.5], [0.5, 0.70, 0.5], swatch::NAVY_GREY),
    );
    m.try_add(
        &mut budget,
        block([-0.24, 0.30, 0.46], [0.24, 0.52, 0.48], swatch::GREEN),
    );
    let mut handles = block([-0.5, 0.54, -0.18], [-0.46, 0.58, 0.18], swatch::NAVY_GREY);
    handles.push(block(
        [0.46, 0.54, -0.18],
        [0.5, 0.58, 0.18],
        swatch::NAVY_GREY,
    ));
    m.try_add(&mut budget, handles);
    // Below one box's triangles, the drum's ten-triangle fallback still fills the box.
    if m.bounds().is_none() {
        let mut child = Model::new();
        child.add(
            taper_box([0.0; 4], false).fit_box(bounds),
            swatch::GREY,
            Look::Flat,
        );
        m.try_add(&mut budget, child);
    }
}

/// An octagonal tan bin with a dark flat lid and a crate sign.
fn trash_can(front: Side) -> BuildingParams {
    let body = Colour::hex(0xd8_bc7c);
    let lid = Colour::hex(0x5c_5434);
    let sign = Colour::hex(0xb8_9c68);
    let ink = Colour::hex(0x4c_4030);
    let masses = vec![Mass {
        rect: [0.0, 0.0, 1.0, 1.0],
        h: 1.0,
        plan: Plan::Octagon,
        sign: Some(sign),
        sign_at: Some([0.15, 0.6, 0.85, 0.8]),
        symbol: Some(Symbol::Crate),
        ink: Some(ink),
        ..Mass::default()
    }];
    BuildingParams::authored(body, front, masses).with_roof_colour(lid)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{CheckOpts, check_recipe, recipe_case};
    use stunt_core::world::OpenModelMesh;

    #[test]
    fn bin_fills_its_box_within_its_budget() {
        let cases = [
            recipe_case("trash-can", r#"{ kind = "trash_can", front = "n" }"#),
            recipe_case("trash-can-default-front", r#"{ kind = "trash_can" }"#),
        ];
        check_recipe::<Bin>(
            &cases,
            &[(50, 0), (20, 1), (2500, 1)],
            CheckOpts {
                fit: Bin::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn drum_fills_its_box_within_its_budget() {
        let cases = [recipe_case("drum", r#"{ kind = "drum" }"#)];
        check_recipe::<Bin>(
            &cases,
            &[(210, 0), (2500, 1)],
            CheckOpts {
                fit: Bin::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    fn drum_mesh(size: [f32; 3]) -> OpenModelMesh {
        let site = Site {
            size,
            seed: 0,
            budget: 2500,
        };
        let mut m = Model::new();
        Bin::build(
            &Params {
                kind: Kind::Drum,
                front: None,
            },
            &site,
            &mut m,
        );
        m.finish_with(size, Bin::FIT)
    }

    #[test]
    fn the_drum_has_two_hoops() {
        let size = [2.0, 2.0, 2.0];
        let mesh = drum_mesh(size);
        let wall = swatch::WALL.0;
        let mut hoops = [0usize; 2];
        for ((corners, _), colours) in mesh.triangles.iter().zip(&mesh.corner_colours) {
            for (p, colour) in corners.iter().zip(colours) {
                if *colour != wall {
                    continue;
                }
                let f = p[1] / size[1];
                if (0.18 - 1e-4..=0.24 + 1e-4).contains(&f) {
                    hoops[0] += 1;
                } else if (0.76 - 1e-4..=0.82 + 1e-4).contains(&f) {
                    hoops[1] += 1;
                } else {
                    panic!("wall-painted vertex at y fraction {f} outside the two hoops");
                }
            }
        }
        assert!(hoops[0] > 0, "the lower hoop is painted");
        assert!(hoops[1] > 0, "the upper hoop is painted");
    }

    #[test]
    fn hooded_bin_fills_its_box_within_its_budget() {
        let cases = [recipe_case("hooded-bin", r#"{ kind = "hooded_bin" }"#)];
        check_recipe::<Bin>(
            &cases,
            &[(33, 0)],
            CheckOpts {
                fit: Bin::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn the_hooded_bin_opens_on_plus_z_under_a_sloped_hood() {
        let size = [0.32, 0.56, 0.32];
        let site = Site {
            size,
            seed: 0,
            budget: budget(33, 0),
        };
        let mut m = Model::new();
        Bin::build(
            &Params {
                kind: Kind::HoodedBin,
                front: None,
            },
            &site,
            &mut m,
        );
        let mesh = m.finish_with(size, Bin::FIT);
        let corners = |colour: Colour| -> Vec<[f32; 3]> {
            mesh.triangles
                .iter()
                .zip(&mesh.corner_colours)
                .flat_map(|((corners, _), colours)| corners.iter().zip(colours))
                .filter(|(_, c)| **c == colour.0)
                .map(|(p, _)| *p)
                .collect()
        };
        let opening = corners(swatch::BLACK);
        assert!(!opening.is_empty());
        assert!(opening.iter().all(|p| p[2] > 0.0 && p[1] > 0.7 * size[1]));
        let hood = corners(swatch::CHROME);
        let front_top = hood
            .iter()
            .filter(|p| p[2] > 0.37 * size[2])
            .map(|p| p[1])
            .fold(0.0f32, f32::max);
        assert!(front_top < 0.92 * size[1], "the hood slopes down to +z");
    }

    #[test]
    fn bin_design_validates_under_the_masses_cap() {
        check_up_to(&design(Side::N), MASSES).unwrap();
    }
}
