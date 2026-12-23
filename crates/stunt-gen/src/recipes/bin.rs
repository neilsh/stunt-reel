//! The bin recipe (#2576): a tan trash can, a red drum and a grey street bin.
//!
//! The can has a domed lid, a swing flap and a crate sign; the drum a dark foot, two ribs and a gear
//! plate on both `z` sides; the street bin a sloped hood (#2362, #3062).

use serde::Deserialize;

use crate::parts::bands;
use crate::parts::symbol::{Symbol, symbols};
use crate::prelude::*;
use crate::recipes::building::MASSES_FLOOR;
use crate::solid::{SideShading, taper_box};

/// The bin recipe.
#[derive(Clone, Copy, Debug)]
pub struct Bin;

/// Which bin a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A small octagonal tan bin with a domed lid, a swing flap and a crate sign.
    TrashCan,
    /// A red drum on a dark foot, with two ribs and a gear plate on both `z` sides.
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
            Kind::TrashCan => trash_can(p.front.unwrap_or(Side::N), site, m),
            Kind::Drum => drum(site, m),
            Kind::HoodedBin => hooded_bin(site, m),
        }
    }

    fn check(_: &Params) -> Result<(), RecipeError> {
        Ok(())
    }
}

/// The corners of a level `sides`-gon whose flat sides stand `r` of the half extents `half`
/// (`[x, z]`) from the axis at height `y`, a flat side facing `+z`.
fn ring(sides: usize, half: [f32; 2], y: f32, r: f32) -> Vec<[f32; 3]> {
    #[expect(clippy::cast_precision_loss, reason = "a few corners")]
    let step = std::f32::consts::TAU / sides as f32;
    let reach = r / (step / 2.0).cos();
    (0..sides)
        .map(|k| {
            #[expect(clippy::cast_precision_loss, reason = "a few corners")]
            let (sin, cos) = (step * (k as f32 + 0.5)).sin_cos();
            [reach * half[0] * cos, y, reach * half[1] * sin]
        })
        .collect()
}

/// One loft of a round body: its `(y share, radius share)` rings in a box `height` tall of half
/// extents `half`.
fn turned(
    sides: usize,
    half: [f32; 2],
    height: f32,
    profile: &[(f32, f32)],
    caps: Caps,
    shading: SideShading,
) -> Option<Solid> {
    let rings: Vec<_> = profile
        .iter()
        .map(|&(y, r)| ring(sides, half, y * height, r))
        .collect();
    Solid::loft(&rings, caps, shading).ok()
}

/// A model of the one solid `solid`, or an empty one.
fn single(solid: Option<Solid>, colour: Colour, look: Look) -> Model {
    let mut model = Model::new();
    if let Some(solid) = solid {
        model.add(solid, colour, look);
    }
    model
}

/// Fills `m`'s box with a ten-triangle tapered box when nothing else fitted the budget.
fn fallback(bounds: Box3, budget: &mut Budget, colour: Colour, m: &mut Model) {
    if m.bounds().is_none() {
        let solid = taper_box([0.0; 4], false).fit_box(bounds);
        m.try_add(budget, single(Some(solid), colour, Look::Flat));
    }
}

/// A red drum on a dark foot: two ribs, a sunk grey lid with two bungs and a gear plate on both `z`
/// sides.
fn drum(site: &Site, m: &mut Model) {
    let Ok(bounds) = site.box3() else {
        return;
    };
    let mut budget = site.budget();
    let [width, height, length] = bounds.size();
    let half = [width / 2.0, length / 2.0];
    let foot = turned(
        12,
        half,
        height,
        &[(0.0, 1.0), (0.03, 1.0), (0.045, 0.90), (0.285, 0.90)],
        Caps::Start,
        SideShading::Faceted,
    );
    m.try_add(&mut budget, single(foot, swatch::NAVY_GREY, Look::Flat));
    let body = turned(
        12,
        half,
        height,
        &[
            (0.285, 0.90),
            (0.31, 1.0),
            (0.335, 0.90),
            (0.665, 0.90),
            (0.69, 1.0),
            (0.715, 0.90),
            (0.955, 0.90),
        ],
        Caps::Neither,
        SideShading::Faceted,
    );
    m.try_add(&mut budget, single(body, swatch::RED, Look::Flat));
    let lid = turned(
        12,
        half,
        height,
        &[
            (0.955, 0.90),
            (0.97, 1.0),
            (1.0, 1.0),
            (1.0, 0.90),
            (0.96, 0.90),
        ],
        Caps::End,
        SideShading::Faceted,
    );
    m.try_add(&mut budget, single(lid, swatch::GREY, Look::Flat));
    // Two bungs off the lid's centre, at `(x, z)` shares of the half extents.
    for ([x, z], r) in [([0.40, 0.20], 0.14), ([-0.35, -0.35], 0.08)] {
        let rings: Vec<Vec<[f32; 3]>> = [0.96, 0.99]
            .into_iter()
            .map(|y| {
                ring(8, half, y * height, r)
                    .into_iter()
                    .map(|p| [p[0] + x * half[0], p[1], p[2] + z * half[1]])
                    .collect()
            })
            .collect();
        let bung = Solid::loft(&rings, Caps::End, SideShading::Faceted).ok();
        m.try_add(&mut budget, single(bung, swatch::NAVY_GREY, Look::Flat));
    }
    for (face, z, proud) in [
        (BoxFace::N, [0.88, 0.985], 0.995),
        (BoxFace::S, [0.015, 0.12], 0.005),
    ] {
        let Ok(plate) = Box3::try_new(
            bounds.point_at([0.26, 0.38, z[0]]),
            bounds.point_at([0.74, 0.62, z[1]]),
        ) else {
            continue;
        };
        let mut child = single(Some(Solid::box_(plate)), swatch::SAND, Look::Flat);
        let mut frame = plate.face_frame(face);
        frame.o[2] = bounds.point_at([0.0, 0.0, proud])[2];
        let gear = symbols(
            Symbol::Gear,
            1,
            swatch::DARK_RED,
            [0.0, 0.0, 1.0, 1.0],
            frame.size(),
        );
        child.push(bands::paint(&frame, swatch::SAND, &gear));
        m.try_add(&mut budget, child);
    }
    // Below the body's triangles, a recognisable box still fills the site at the floor.
    fallback(bounds, &mut budget, swatch::RED, m);
}

/// The trash can's tan body.
const CAN_BODY: Colour = Colour::hex(0xd8_bc7c);
/// The trash can's domed olive lid.
const CAN_DOME: Colour = Colour::hex(0x7c_7048);
/// The trash can's rim and foot band.
const CAN_RIM: Colour = Colour::hex(0x5c_5434);
/// The trash can's sign board.
const CAN_SIGN: Colour = Colour::hex(0xb8_9c68);
/// The mark on the trash can's sign.
const CAN_INK: Colour = Colour::hex(0x4c_4030);

/// The body's `(y share, radius share)` at its foot and shoulder.
const CAN_WALL: [(f32, f32); 2] = [(0.0, 0.86), (0.70, 0.97)];
/// The dome's `(y share, radius share)` at its foot and first ring, which carry the flap.
const CAN_FLAP: [(f32, f32); 2] = [(0.75, 0.96), (0.90, 0.80)];

/// An octagonal tan bin with a domed lid, its swing flap, push bar and crate sign facing `front`.
fn trash_can(front: Side, site: &Site, m: &mut Model) {
    let Ok(bounds) = site.box3() else {
        return;
    };
    let mut budget = site.budget();
    let [width, height, length] = bounds.size();
    // Drawn facing `+z` in a box with `x` and `z` swapped for a side front, then turned.
    let (width, length, turn) = match front {
        Side::N => (width, length, 0.0),
        Side::E => (length, width, 90.0),
        Side::S => (width, length, 180.0),
        Side::W => (length, width, 270.0),
    };
    let half = [width / 2.0, length / 2.0];
    let mut can = Model::new();
    let body = turned(
        8,
        half,
        height,
        &CAN_WALL,
        Caps::Start,
        SideShading::Faceted,
    );
    can.try_add(&mut budget, single(body, CAN_BODY, Look::Flat));
    let dome = turned(
        8,
        half,
        height,
        &[CAN_FLAP[0], CAN_FLAP[1], (0.97, 0.50), (1.0, 0.0)],
        Caps::Neither,
        SideShading::Smooth,
    );
    can.try_add(&mut budget, single(dome, CAN_DOME, Look::Gouraud));
    let rim = turned(
        8,
        half,
        height,
        &[(0.69, 1.0), (0.75, 1.0)],
        Caps::End,
        SideShading::Faceted,
    );
    can.try_add(&mut budget, single(rim, CAN_RIM, Look::Flat));
    can.try_add(
        &mut budget,
        single(swing_flap(half, height), swatch::BLACK, Look::Flat),
    );
    can.try_add(&mut budget, crate_sign(half, height));
    let bar = Box3::try_new(
        [-0.24 * half[0], 0.765 * height, 0.92 * half[1]],
        [0.24 * half[0], 0.785 * height, half[1]],
    );
    can.try_add(
        &mut budget,
        single(bar.ok().map(Solid::box_), swatch::CHROME, Look::Flat),
    );
    let foot = turned(
        8,
        half,
        height,
        &[(0.0, 0.90), (0.05, 0.90)],
        Caps::End,
        SideShading::Faceted,
    );
    can.try_add(&mut budget, single(foot, CAN_RIM, Look::Flat));
    let Ok(own) = Box3::from_size([width, height, length]) else {
        return;
    };
    fallback(own, &mut budget, CAN_BODY, &mut can);
    m.push(can.yaw_deg(turn));
}

/// The dark flap on the dome's `+z` facet, a slab 6 mm proud of it.
fn swing_flap(half: [f32; 2], height: f32) -> Option<Solid> {
    let [(y0, r0), (y1, r1)] = CAN_FLAP;
    // The facet's half width per unit radius, inset 12% each side.
    let reach = (std::f32::consts::PI / 8.0).tan() * half[0] * 0.76;
    let corner = |t: f32, side: f32| {
        let r = r0 + t * (r1 - r0);
        [side * reach * r, (y0 + t * (y1 - y0)) * height, r * half[1]]
    };
    let base = [
        corner(0.15, -1.0),
        corner(0.15, 1.0),
        corner(0.85, 1.0),
        corner(0.85, -1.0),
    ];
    let (up, out) = ((r0 - r1) * half[1], (y1 - y0) * height);
    let norm = up.hypot(out);
    let lift = |[x, y, z]: [f32; 3]| [x, y + 0.006 * up / norm, z + 0.006 * out / norm];
    let rings = [base.to_vec(), base.map(lift).to_vec()];
    Solid::loft(&rings, Caps::Both, SideShading::Faceted).ok()
}

/// The crate sign on the body's `+z` side, following its taper 2 mm proud.
fn crate_sign(half: [f32; 2], height: f32) -> Model {
    let [(y0, r0), (y1, r1)] = CAN_WALL;
    let z = |y: f32| (r0 + (y - y0) / (y1 - y0) * (r1 - r0)) * half[1] + 0.002;
    let (lo, hi) = (0.38, 0.605);
    let frame = FaceFrame {
        o: [-0.32 * half[0], lo * height, z(lo)],
        u: [0.64 * half[0], 0.0, 0.0],
        v: [0.0, (hi - lo) * height, z(hi) - z(lo)],
    };
    let mark = symbols(
        Symbol::Crate,
        1,
        CAN_INK,
        [0.0, 0.0, 1.0, 1.0],
        frame.size(),
    );
    bands::paint(&frame, CAN_SIGN, &mark)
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
    fn the_drum_stands_on_a_dark_foot() {
        let size = [2.0, 2.0, 2.0];
        let mesh = drum_mesh(size);
        let foot = painted(&mesh, swatch::NAVY_GREY);
        let low = foot
            .iter()
            .filter(|p| p[1] <= 0.285 * size[1] + 1e-4)
            .count();
        let bungs = foot
            .iter()
            .filter(|p| p[1] >= 0.96 * size[1] - 1e-4)
            .count();
        assert!(low > 0, "the foot is painted");
        assert!(bungs > 0, "the lid has bungs");
        assert_eq!(low + bungs, foot.len(), "nothing dark between foot and lid");
        assert!(
            painted(&mesh, swatch::RED)
                .iter()
                .all(|p| p[1] >= 0.285 * size[1] - 1e-4)
        );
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

    fn mesh(kind: Kind, front: Option<Side>, size: [f32; 3]) -> OpenModelMesh {
        let site = Site {
            size,
            seed: 0,
            budget: 2000,
        };
        let mut m = Model::new();
        Bin::build(&Params { kind, front }, &site, &mut m);
        m.finish_with(size, FitMode::Exact)
    }

    fn painted(mesh: &OpenModelMesh, colour: Colour) -> Vec<[f32; 3]> {
        mesh.triangles
            .iter()
            .zip(&mesh.corner_colours)
            .flat_map(|((corners, _), colours)| corners.iter().zip(colours))
            .filter(|(_, c)| **c == colour.0)
            .map(|(p, _)| *p)
            .collect()
    }

    #[test]
    fn the_drum_has_two_ribs_between_its_hoops() {
        let size = [2.0, 2.0, 2.0];
        let red = painted(&mesh(Kind::Drum, None, size), swatch::RED);
        for rib in [0.31, 0.69] {
            assert!(
                red.iter()
                    .any(|p| (p[1] / size[1] - rib).abs() < 1e-4 && (p[0].abs() > 0.99)),
                "a rib reaches the side at {rib}"
            );
        }
    }

    #[test]
    fn the_drum_shows_its_gear_front_and_back() {
        let sand = painted(&mesh(Kind::Drum, None, [2.0, 2.0, 2.0]), swatch::SAND);
        assert!(sand.iter().any(|p| p[2] > 0.98), "{sand:?}");
        assert!(sand.iter().any(|p| p[2] < -0.98), "{sand:?}");
    }

    #[test]
    fn the_trash_can_flap_faces_its_front() {
        let size = [2.0, 2.0, 2.0];
        for (front, axis, sign) in [
            (Side::N, 2, 1.0),
            (Side::E, 0, 1.0),
            (Side::S, 2, -1.0),
            (Side::W, 0, -1.0),
        ] {
            let flap = painted(&mesh(Kind::TrashCan, Some(front), size), swatch::BLACK);
            assert!(!flap.is_empty());
            assert!(
                flap.iter()
                    .all(|p| sign * p[axis] > 0.5 && p[1] > 0.7 * size[1]),
                "{front:?}: {flap:?}"
            );
        }
    }

    #[test]
    fn the_trash_can_lid_is_domed() {
        let size = [2.0, 2.0, 2.0];
        let dome = painted(&mesh(Kind::TrashCan, None, size), CAN_DOME);
        let width = |y: f32| {
            dome.iter()
                .filter(|p| (p[1] - y * size[1]).abs() < 1e-4)
                .map(|p| p[0].abs())
                .fold(0.0f32, f32::max)
        };
        assert!(width(0.75) > width(0.90) && width(0.90) > width(0.97));
    }
}
