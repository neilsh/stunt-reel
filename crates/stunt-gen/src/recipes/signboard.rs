//! Signboard props (#2341): a green scoreboard on two tall legs and a framed notice board on
//! three tall legs.
//!
//! Each kind builds from closed flat-shaded boxes and [`post`] legs in the final box orientation;
//! the scoreboard's `pennants` feature adds three masts with flags above the board.

use serde::Deserialize;

use crate::parts::post::post;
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
}

/// A feature some signboard kinds add.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Feature {
    /// Three masts with coloured pennants above the scoreboard.
    Pennants,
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
        let pennants = p.features.contains(&Feature::Pennants);
        match p.kind {
            Kind::Scoreboard => scoreboard(bounds, &mut budget, m, pennants),
            Kind::Notice => notice(bounds, &mut budget, m),
        }
    }

    fn check(p: &Params) -> Result<(), RecipeError> {
        if p.features.contains(&Feature::Pennants) && p.kind != Kind::Scoreboard {
            return Err(RecipeError::invalid("pennants are only for a scoreboard"));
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
    let Ok(bounds) = Box3::try_new(lo, hi) else {
        return;
    };
    if bounds.width() <= 0.0 || bounds.height() <= 0.0 || bounds.length() <= 0.0 {
        return;
    }
    let mut child = Model::new();
    child.add(Solid::box_(bounds), colour, Look::Flat);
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

/// Builds the scoreboard into `m`, with its pennants when `pennants`.
fn scoreboard(bounds: Box3, budget: &mut Budget, m: &mut Model, pennants: bool) {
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
    add_box(
        m,
        budget,
        at(bounds, [0.12, 0.62, 0.35]),
        at(bounds, [0.88, 0.86, 0.65]),
        SCORE_BOARD,
    );
    let slab_z = [0.64f32, 0.665];
    for y in [0.80f32, 0.74, 0.68] {
        add_slab(
            bounds,
            budget,
            m,
            [0.20, 0.60],
            [y, y + 0.03],
            slab_z,
            SCORE_WHITE,
        );
    }
    for x in [0.66f32, 0.76] {
        for y in [0.80f32, 0.74, 0.68] {
            add_slab(
                bounds,
                budget,
                m,
                [x, x + 0.04],
                [y, y + 0.02],
                slab_z,
                SCORE_WHITE,
            );
        }
    }
    if pennants {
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
        ];
        check_recipe::<Signboard>(
            &cases,
            &[(56, 0), (56, 0)],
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
}
