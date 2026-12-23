//! Signboard props: a green scoreboard on two tall legs, a framed notice board on three tall
//! legs (#2341), a road-sign gantry (#2353) and an airport sign (#3086).
//!
//! Each kind builds from closed flat-shaded boxes in the final box orientation, the first two on
//! [`post`] legs; the airport sign adds extruded plates and [`symbols`] as closed boxes, and
//! tapered footings. The scoreboard's `pennants` feature adds three masts with flags above the board, and its `lit`
//! feature makes the board and its bars and grid glow at night.

use serde::Deserialize;
use stunt_core::contracts::EmissiveMaterial;

use crate::parts::bands::runs;
use crate::parts::post::post;
use crate::parts::symbol::{Symbol, symbols};
use crate::prelude::*;
use crate::solid::taper_box;

/// The signboard recipe.
#[derive(Clone, Copy, Debug)]
pub struct Signboard;

/// Which signboard prop a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A green scoreboard on two tall legs.
    Scoreboard,
    /// A framed notice board on three tall legs.
    Notice,
    /// A road-sign gantry: a post on a footing at each end, a beam between them and a sign board
    /// hung over the road.
    Gantry,
    /// A green board on two posts with an aeroplane and a struck-through cup (#3086).
    AirportSign,
}

/// A feature some signboard kinds add.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Feature {
    /// Three masts with coloured pennants above the scoreboard.
    Pennants,
    /// The scoreboard's board glows green at night in the modern look, and its bars and grid warm
    /// white.
    Lit,
}

/// What a signboard row says.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which signboard prop it is.
    pub kind: Kind,
    /// The extra features its kind draws.
    #[serde(default)]
    pub features: Vec<Feature>,
}

/// The scoreboard's green legs.
const SCORE_LEG: Colour = Colour::rgb(0x50, 0x6a, 0x5c);
/// The scoreboard's dark green board.
const SCORE_BOARD: Colour = Colour::rgb(0x44, 0x60, 0x50);
/// The light a lit scoreboard's board adds at night, dim enough that its bars stand out.
const SCORE_GLOW: [u8; 3] = [0x10, 0x50, 0x2c];
/// The light a lit scoreboard's bars and grid add at night.
const FIGURE_GLOW: [u8; 3] = [0xd0, 0xc0, 0x80];
/// The scoreboard's white bars and grid.
const SCORE_WHITE: Colour = Colour::rgb(0xf0, 0xf0, 0xf0);
/// The pennants' grey masts.
const PENNANT_MAST: Colour = Colour::rgb(0x8c, 0x8c, 0x8c);
/// The first mast's red pennant.
const PENNANT_RED: Colour = Colour::rgb(0xd0, 0x30, 0x30);
/// The second mast's green pennant.
const PENNANT_GREEN: Colour = Colour::rgb(0x38, 0x90, 0x48);
/// The third mast's gold pennant.
const PENNANT_GOLD: Colour = Colour::rgb(0xd8, 0xa0, 0x40);
/// The notice board's grey legs.
const NOTICE_LEG: Colour = Colour::rgb(0x8c, 0x8c, 0x8c);
/// The notice board's dark red frame.
const NOTICE_FRAME: Colour = Colour::rgb(0x84, 0x30, 0x38);
/// The notice board's off-white panel.
const NOTICE_PANEL: Colour = Colour::rgb(0xf4, 0xf4, 0xf0);
/// The notice board's grey bars.
const NOTICE_BAR: Colour = Colour::rgb(0x9a, 0x9a, 0x9a);
/// The gantry's concrete footings.
const GANTRY_FOOTING: Colour = swatch::GREY;
/// The gantry's steel posts.
const GANTRY_POST: Colour = Colour::rgb(0x8c, 0x90, 0x94);
/// The gantry's darker steel beam and walkway.
const GANTRY_BEAM: Colour = swatch::NAVY_GREY;
/// The gantry board's highway green, bluer than the scoreboard's.
const GANTRY_GREEN: Colour = Colour::rgb(0x1c, 0x6a, 0x48);
/// The airport sign's green, lighter than the gantry's, whose classic snap is an olive.
const AIRPORT_GREEN: Colour = Colour::rgb(0x3a, 0x78, 0x3c);
/// The gantry board's off-white border, short of the white that blooms at dusk in the modern look.
const GANTRY_BORDER: Colour = Colour::rgb(0xc4, 0xc8, 0xcc);

impl Recipe for Signboard {
    const NAME: &'static str = "signboard";
    const FLOOR: u32 = 60;
    const FIT: FitMode = FitMode::Stretch;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let Ok(bounds) = site.box3() else {
            return;
        };
        let mut budget = site.budget();
        match p.kind {
            Kind::Scoreboard => scoreboard(bounds, &mut budget, m, &p.features),
            Kind::Notice => notice(bounds, &mut budget, m),
            Kind::Gantry => gantry(bounds, &mut budget, m),
            Kind::AirportSign => airport_sign(bounds, &mut budget, m),
        }
    }

    fn check(p: &Params) -> Result<(), RecipeError> {
        if !p.features.is_empty() && p.kind != Kind::Scoreboard {
            return Err(RecipeError::invalid(
                "pennants and lit are only for a scoreboard",
            ));
        }
        Ok(())
    }
}

/// The point at the fractional position `f` of `b`.
fn at(b: Box3, f: [f32; 3]) -> [f32; 3] {
    b.point_at(f)
}

/// Adds `child` to `m` when `budget` can pay for it.
fn add(m: &mut Model, budget: &mut Budget, child: Model) {
    m.try_add(budget, child);
}

/// Adds a closed flat-shaded box from `lo` to `hi` when it has volume and `budget` can pay for it.
fn add_box(m: &mut Model, budget: &mut Budget, lo: [f32; 3], hi: [f32; 3], colour: Colour) {
    add_box_as(m, budget, [lo, hi], colour, Look::Flat);
}

/// [`add_box`] from `lo` to `hi` in `look`.
fn add_box_as(
    m: &mut Model,
    budget: &mut Budget,
    [lo, hi]: [[f32; 3]; 2],
    colour: Colour,
    look: Look,
) {
    let Ok(bounds) = Box3::try_new(lo, hi) else {
        return;
    };
    if bounds.width() <= 0.0 || bounds.height() <= 0.0 || bounds.length() <= 0.0 {
        return;
    }
    let mut child = Model::new();
    child.add(Solid::box_(bounds), colour, look);
    add(m, budget, child);
}

/// Adds a flat-shaded rectangular face slab on the `+z` face of a board from `z0` to `z1`.
fn add_slab(
    bounds: Box3,
    budget: &mut Budget,
    m: &mut Model,
    x: [f32; 2],
    y: [f32; 2],
    z: [f32; 2],
    colour: Colour,
) {
    add_box(
        m,
        budget,
        at(bounds, [x[0], y[0], z[0]]),
        at(bounds, [x[1], y[1], z[1]]),
        colour,
    );
}

/// Builds the scoreboard into `m` with its `features`.
fn scoreboard(bounds: Box3, budget: &mut Budget, m: &mut Model, features: &[Feature]) {
    let [width, height, _] = bounds.size();
    for x in [0.3f32, 0.7] {
        add(
            m,
            budget,
            post(
                at(bounds, [x, 0.0, 0.5]),
                0.62 * height,
                0.02 * width,
                SCORE_LEG,
            ),
        );
    }
    let look = |glow| {
        if features.contains(&Feature::Lit) {
            Look::Emissive(EmissiveMaterial::night(glow))
        } else {
            Look::Flat
        }
    };
    add_box_as(
        m,
        budget,
        [
            at(bounds, [0.12, 0.62, 0.35]),
            at(bounds, [0.88, 0.86, 0.65]),
        ],
        SCORE_BOARD,
        look(SCORE_GLOW),
    );
    let mut figure = |x: [f32; 2], y: [f32; 2]| {
        add_box_as(
            m,
            budget,
            [
                at(bounds, [x[0], y[0], 0.64]),
                at(bounds, [x[1], y[1], 0.665]),
            ],
            SCORE_WHITE,
            look(FIGURE_GLOW),
        );
    };
    for y in [0.80f32, 0.74, 0.68] {
        figure([0.20, 0.60], [y, y + 0.03]);
    }
    for x in [0.66f32, 0.76] {
        for y in [0.80f32, 0.74, 0.68] {
            figure([x, x + 0.04], [y, y + 0.02]);
        }
    }
    if features.contains(&Feature::Pennants) {
        for x in [0.25f32, 0.5, 0.75] {
            let base = at(bounds, [x, 0.86, 0.5]);
            let top = at(bounds, [x, 0.98, 0.5]);
            add(
                m,
                budget,
                post(base, top[1] - base[1], 0.005 * width, PENNANT_MAST),
            );
        }
        for (x, colour) in [
            (0.25f32, PENNANT_RED),
            (0.5, PENNANT_GREEN),
            (0.75, PENNANT_GOLD),
        ] {
            let Ok(pennant_box) = Box3::try_new(
                at(bounds, [x, 0.93, 0.49]),
                at(bounds, [x + 0.12, 0.98, 0.51]),
            ) else {
                continue;
            };
            let mut child = Model::new();
            child.add(
                taper_box([0.0, 1.0, 0.0, 0.0], true).fit_box(pennant_box),
                colour,
                Look::Flat,
            );
            add(m, budget, child);
        }
    }
}

/// Builds the road-sign gantry into `m`, spanning `x`: footings, posts, the beam, the board and
/// both its faces, then the walkway ledge under it.
fn gantry(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let mut part = |lo: [f32; 3], hi: [f32; 3], colour| {
        add_box(m, budget, at(bounds, lo), at(bounds, hi), colour);
    };
    for [x0, x1] in [[0.0f32, 0.12], [0.88, 1.0]] {
        part([x0, 0.0, 0.0], [x1, 0.07, 1.0], GANTRY_FOOTING);
    }
    for [x0, x1] in [[0.025f32, 0.095], [0.905, 0.975]] {
        part([x0, 0.07, 0.2], [x1, 0.89, 0.8], GANTRY_POST);
    }
    part([0.0, 0.88, 0.18], [1.0, 1.0, 0.82], GANTRY_BEAM);
    part([0.23, 0.66, 0.42], [0.77, 0.89, 0.58], GANTRY_BORDER);
    for z in [[0.575f32, 0.62], [0.38, 0.425]] {
        part([0.245, 0.685, z[0]], [0.755, 0.855, z[1]], GANTRY_GREEN);
    }
    part([0.095, 0.62, 0.3], [0.905, 0.645, 0.7], GANTRY_BEAM);
}

/// Builds the airport sign into `m`: the board, posts, roundel, marks and back stiffeners.
fn airport_sign(b: Box3, budget: &mut Budget, m: &mut Model) {
    let [w, h, _] = b.size();
    let mut part = |lo: [f32; 3], hi: [f32; 3], colour| {
        add_box(m, budget, at(b, lo), at(b, hi), colour);
    };
    part([0.0, 0.36, 0.46], [1.0, 1.0, 0.62], GANTRY_BORDER);
    part([0.02, 0.39, 0.60], [0.98, 0.97, 0.70], AIRPORT_GREEN);
    part([0.02, 0.39, 0.36], [0.98, 0.97, 0.48], AIRPORT_GREEN);
    for [x0, x1] in [[0.13f32, 0.17], [0.83, 0.87]] {
        part([x0, 0.0, 0.10], [x1, 0.93, 0.38], GANTRY_POST);
    }
    let r = (0.15 * w).min(0.22 * h);
    let centre = [0.755f32, 0.68];
    let disc = |r: f32| -> Vec<[f32; 2]> {
        (0..12)
            .map(|k| {
                let a = std::f32::consts::TAU * (k as f32 + 0.5) / 12.0;
                [r * a.cos(), r * a.sin()]
            })
            .collect()
    };
    add_plate(m, budget, b, centre, &disc(r), [0.68, 0.80], PENNANT_RED);
    add_plate(
        m,
        budget,
        b,
        centre,
        &disc(0.8 * r),
        [0.78, 0.88],
        GANTRY_BORDER,
    );
    add_symbol(
        m,
        budget,
        b,
        Symbol::Plane,
        [0.08, 0.41, 0.44, 0.95],
        [0.68, 0.84],
        GANTRY_BORDER,
    );
    let (sx, sy) = (0.65 * r / w, 0.65 * r / h);
    let cup = [
        centre[0] - sx,
        centre[1] - sy,
        centre[0] + sx,
        centre[1] + sy,
    ];
    add_symbol(m, budget, b, Symbol::Cup, cup, [0.86, 0.94], GANTRY_BEAM);
    // The slash runs from the upper left to the lower right, its ends inside the ring.
    let (c, d) = (0.62 * r, 0.045 * r);
    let slash = [
        [-c - d, c - d],
        [c - d, -c - d],
        [c + d, -c + d],
        [-c + d, c + d],
    ];
    add_plate(m, budget, b, centre, &slash, [0.92, 1.0], PENNANT_RED);
    for y in [0.50f32, 0.82] {
        add_box(
            m,
            budget,
            at(b, [0.06, y, 0.20]),
            at(b, [0.94, y + 0.05, 0.38]),
            GANTRY_POST,
        );
    }
    for x in [0.15f32, 0.85] {
        let Ok(foot) = Box3::try_new(at(b, [x - 0.05, 0.0, 0.0]), at(b, [x + 0.05, 0.06, 0.48]))
        else {
            continue;
        };
        let mut child = Model::new();
        child.add(
            taper_box([0.2, 0.2, 0.15, 0.15], true).fit_box(foot),
            GANTRY_FOOTING,
            Look::Flat,
        );
        add(m, budget, child);
    }
}

/// Adds the convex or concave `outline`, metres about the face fraction `centre`, as a closed
/// plate over the depth fractions `z`.
fn add_plate(
    m: &mut Model,
    budget: &mut Budget,
    b: Box3,
    centre: [f32; 2],
    outline: &[[f32; 2]],
    z: [f32; 2],
    colour: Colour,
) {
    let [cx, cy, z0] = at(b, [centre[0], centre[1], z[0]]);
    let z1 = at(b, [0.0, 0.0, z[1]])[2];
    let points: Vec<_> = outline.iter().map(|p| [cx + p[0], cy + p[1]]).collect();
    let Ok(profile) = Profile::poly(&points) else {
        return;
    };
    if let Ok(solid) = Solid::extrude(&profile, Axis::Z, z0..z1, Caps::Both) {
        let mut child = Model::new();
        child.add(solid, colour, Look::Flat);
        add(m, budget, child);
    }
}

/// Adds `symbol` in `ink` over the face fractions `rect` as one child of closed boxes, one per
/// run of a row, each lapping under the row below so that no two share an edge.
fn add_symbol(
    m: &mut Model,
    budget: &mut Budget,
    b: Box3,
    symbol: Symbol,
    rect: [f32; 4],
    z: [f32; 2],
    ink: Colour,
) {
    let [w, h, _] = b.size();
    let lap = 0.001;
    let mut child = Model::new();
    let ground = ink.contrast();
    for ([s0, t0, s1, t1], colour, _) in runs(ground, &symbols(symbol, 1, ink, rect, [w, h])) {
        if colour != Some(ink) {
            continue;
        }
        if let Ok(cell) = Box3::try_new(at(b, [s0, t0 - lap, z[0]]), at(b, [s1, t1, z[1]])) {
            child.add(Solid::box_(cell), ink, Look::Flat);
        }
    }
    add(m, budget, child);
}

/// Builds the notice board into `m`.
fn notice(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let [width, height, _] = bounds.size();
    for x in [0.2f32, 0.5, 0.8] {
        add(
            m,
            budget,
            post(
                at(bounds, [x, 0.0, 0.5]),
                0.80 * height,
                0.02 * width,
                NOTICE_LEG,
            ),
        );
    }
    add_box(
        m,
        budget,
        at(bounds, [0.1, 0.78, 0.42]),
        at(bounds, [0.9, 1.0, 0.58]),
        NOTICE_FRAME,
    );
    add_slab(
        bounds,
        budget,
        m,
        [0.13, 0.87],
        [0.81, 0.97],
        [0.57, 0.595],
        NOTICE_PANEL,
    );
    for y in [[0.86f32, 0.88], [0.91, 0.93]] {
        add_slab(
            bounds,
            budget,
            m,
            [0.20, 0.80],
            y,
            [0.590, 0.605],
            NOTICE_BAR,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{CheckOpts, RecipeCase, check_recipe};
    use stunt_core::world::OpenModelMesh;

    const SCOREBOARD_ROW: &str = r#"{ kind = "scoreboard", features = ["pennants"] }"#;
    const NOTICE_ROW: &str = r#"{ kind = "notice" }"#;
    const SCOREBOARD_PLAIN_ROW: &str = r#"{ kind = "scoreboard" }"#;
    const GANTRY_ROW: &str = r#"{ kind = "gantry" }"#;

    fn row(text: &str) -> toml::Value {
        let doc: toml::Value = toml::from_str(&format!("p = {text}")).expect("TOML row");
        doc.get("p").cloned().expect("row value")
    }

    fn case(label: &'static str, text: &'static str) -> RecipeCase<'static, Params> {
        let params: Params = row(text).try_into().expect("params");
        RecipeCase {
            label,
            params,
            toml: text,
            flat: false,
        }
    }

    fn site(size: [f32; 3], budget: u32) -> Site {
        Site {
            size,
            seed: 0,
            budget,
        }
    }

    fn corners_with(mesh: &OpenModelMesh, colour: [u8; 3]) -> Vec<[f32; 3]> {
        let mut out = Vec::new();
        for ((corners, _), colours) in mesh.triangles.iter().zip(&mesh.corner_colours) {
            for (corner, rgb) in corners.iter().zip(colours) {
                if *rgb == colour {
                    out.push(*corner);
                }
            }
        }
        out
    }

    #[test]
    fn rows_fill_their_boxes_with_closed_outward_solids() {
        let cases = [
            case("scoreboard-pennants", SCOREBOARD_ROW),
            case("notice", NOTICE_ROW),
            case("gantry", GANTRY_ROW),
            case("airport-sign", r#"{ kind = "airport_sign" }"#),
        ];
        check_recipe::<Signboard>(
            &cases,
            &[(56, 0), (56, 0), (24, 8), (65, 0)],
            CheckOpts {
                fit: Signboard::FIT,
                closed_solids: true,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn a_feature_its_kind_does_not_draw_is_rejected() {
        for bad in [
            r#"{ kind = "notice", features = ["pennants"] }"#,
            r#"{ kind = "notice", features = ["lit"] }"#,
            "{}",
            r#"{ kind = "notice", rise = 1.0 }"#,
        ] {
            let err = check_row(Signboard::NAME, row(bad)).expect_err(bad);
            assert!(err.to_string().contains(Signboard::NAME), "{bad}: {err}");
        }
    }

    #[test]
    fn the_board_stands_on_its_legs() {
        for (label, text, size, colour, floor) in [
            (
                "scoreboard",
                SCOREBOARD_ROW,
                [8.3f32, 18.3, 1.46],
                [0x44, 0x60, 0x50],
                0.6f32,
            ),
            (
                "notice",
                NOTICE_ROW,
                [7.8f32, 19.5, 2.9],
                [0x84, 0x30, 0x38],
                0.75f32,
            ),
        ] {
            let mesh = build_row(Signboard::NAME, row(text), &site(size, 3000))
                .unwrap_or_else(|err| panic!("{label}: {err}"));
            let corners = corners_with(&mesh, colour);
            assert!(!corners.is_empty(), "{label}: board corners");
            let lowest = corners.iter().map(|p| p[1]).fold(f32::INFINITY, f32::min);
            assert!(
                lowest >= floor * size[1],
                "{label}: board corner at {lowest} below {}",
                floor * size[1]
            );
        }
    }

    /// The gantry's board hangs between its posts, under the beam and clear of the road.
    #[test]
    fn the_gantry_board_hangs_between_its_posts() {
        let size = [10.66, 4.69, 2.14];
        let mesh =
            build_row(Signboard::NAME, row(GANTRY_ROW), &site(size, 240)).expect("gantry builds");
        let board = corners_with(&mesh, GANTRY_GREEN.into());
        assert!(!board.is_empty(), "board corners");
        let posts = corners_with(&mesh, GANTRY_FOOTING.into());
        assert!(
            posts.iter().any(|p| p[0] < -0.4 * size[0])
                && posts.iter().any(|p| p[0] > 0.4 * size[0]),
            "a footing at each end"
        );
        for p in &board {
            assert!(p[0].abs() < 0.3 * size[0], "board between the posts: {p:?}");
            assert!(
                p[1] > 0.55 * size[1] && p[1] < 0.9 * size[1],
                "board height: {p:?}"
            );
        }
    }

    /// Seen from behind, the airport sign shows its green board, border and steel and no mark.
    #[test]
    fn the_airport_sign_back_is_plain() {
        let size = [3.3, 2.2, 0.27];
        let mesh = build_row(
            Signboard::NAME,
            row(r#"{ kind = "airport_sign" }"#),
            &site(size, 650),
        )
        .expect("airport sign builds");
        for ink in [PENNANT_RED, GANTRY_BEAM] {
            let marks = corners_with(&mesh, ink.into());
            assert!(!marks.is_empty(), "{ink:?} drawn");
            assert!(marks.iter().all(|p| p[2] > 0.0), "{ink:?} in front only");
        }
        // The border's own corners lie on the box's sides; every other pale corner is a mark's.
        let pale = corners_with(&mesh, GANTRY_BORDER.into());
        let marks: Vec<_> = pale
            .iter()
            .filter(|p| p[0].abs() < 0.49 * size[0])
            .collect();
        assert!(
            marks.iter().any(|p| p[0] < 0.0),
            "the aeroplane is on the left"
        );
        assert!(
            marks.iter().any(|p| p[0] > 0.0),
            "the roundel is on the right"
        );
        assert!(marks.iter().all(|p| p[2] > 0.0), "pale marks in front only");
        let steel = corners_with(&mesh, GANTRY_POST.into());
        assert!(
            steel.iter().any(|p| p[2] < 0.0 && p[1] > 0.8 * size[1]),
            "posts and stiffeners stand behind the board"
        );
    }

    #[test]
    fn the_pennants_stand_above_the_board() {
        let size = [8.3, 18.3, 1.46];
        let with = build_row(Signboard::NAME, row(SCOREBOARD_ROW), &site(size, 3000))
            .expect("scoreboard with pennants builds");
        let red = corners_with(&with, [0xd0, 0x30, 0x30]);
        assert!(!red.is_empty(), "red pennant corners");
        assert!(
            red.iter().any(|p| p[1] > 0.86 * size[1]),
            "red pennant above 0.86 of the box height: {red:?}"
        );
        let without = build_row(
            Signboard::NAME,
            row(SCOREBOARD_PLAIN_ROW),
            &site(size, 3000),
        )
        .expect("plain scoreboard builds");
        assert!(
            corners_with(&without, [0xd0, 0x30, 0x30]).is_empty(),
            "a scoreboard without pennants has no pennant geometry"
        );
    }

    /// `lit` makes the board and its figures, and nothing else, glow at night, and changes no
    /// colour or corner.
    #[test]
    fn a_lit_scoreboard_glows_only_on_its_board_and_figures() {
        let size = [8.3, 18.3, 1.46];
        let build = |text| build_row(Signboard::NAME, row(text), &site(size, 3000)).expect(text);
        let plain = build(SCOREBOARD_ROW);
        let lit = build(r#"{ kind = "scoreboard", features = ["pennants", "lit"] }"#);
        assert_eq!(lit.triangles, plain.triangles);
        assert_eq!(lit.corner_colours, plain.corner_colours);
        assert!(plain.materials.is_empty());
        let mut glowing = [0, 0];
        for (index, colours) in lit.corner_colours.iter().enumerate() {
            let want = match colours[0] {
                [0x44, 0x60, 0x50] => {
                    glowing[0] += 1;
                    EmissiveMaterial::night(SCORE_GLOW)
                }
                [0xf0, 0xf0, 0xf0] => {
                    glowing[1] += 1;
                    EmissiveMaterial::night(FIGURE_GLOW)
                }
                _ => EmissiveMaterial::default(),
            };
            let slot = usize::from(lit.material_slot(index));
            assert_eq!(lit.materials.slots().nth(slot), Some(&want), "{index}");
        }
        assert_eq!(
            glowing,
            [12, 9 * 12],
            "a board and nine figures, six sides each"
        );
    }
}
