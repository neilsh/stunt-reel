//! The wall recipe (#2576, #2348): a mauve diagonal wall, plus painted backdrops, flats and
//! mural stages.
//!
//! `diagonal` keeps the authored masses design; the other kinds paint or stack simple boxes
//! and prisms in the site box's fractions.

use core::f32::consts::PI;

use serde::Deserialize;

use crate::prelude::*;
use crate::recipes::building::{
    BuildingParams, MASSES, MASSES_FLOOR, Mass, build_masses, check_up_to,
};
use crate::solid::{BottomCap, PrismSpec, SideShading, prism, taper_box};

/// The wall recipe.
#[derive(Clone, Copy, Debug)]
pub struct Wall;

/// Which wall a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A diagonal wall in four stepped segments with a doorway.
    Diagonal,
    /// A painted mountain scene on a back frame.
    Backdrop,
    /// A flat canvas on a back toggle frame with pale front trim.
    Flat,
    /// A small stage with a floor, painted back wall, wing flats and footlights.
    MuralStage,
}

/// A flat's canvas colour.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Style {
    /// An olive canvas.
    Olive,
    /// A brick-red canvas.
    Brick,
}

/// What a wall row says.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which wall it is.
    pub kind: Kind,
    /// The side its doorway faces; `+z` when absent.
    #[serde(default)]
    pub front: Option<Side>,
    /// The flat's canvas colour; required for `flat`, rejected for every other kind.
    #[serde(default)]
    pub style: Option<Style>,
}

/// The mountain picture's sky.
const SKY: Colour = Colour::hex(0x88_b8_e0);
/// The mountain picture's foothill band.
const BAND: Colour = Colour::hex(0x5a_80_40);
/// The mountain picture's peaks.
const PEAK: Colour = Colour::hex(0x9c_74_4c);
/// The mountain picture's snow caps.
const CAP: Colour = Colour::hex(0xf4_f4_f4);
/// The dark timber frame.
const FRAME: Colour = Colour::hex(0x4a_3020);
/// The olive flat canvas.
const OLIVE: Colour = Colour::hex(0x7c_7a_3c);
/// The brick flat canvas.
const BRICK: Colour = Colour::hex(0x8c_4a_38);
/// The pale front trim.
const TRIM: Colour = Colour::hex(0xf0_f0_e8);
/// The mural stage's floor and lip.
const STAGE: Colour = Colour::hex(0x7a_50_34);
/// The mural stage's back wall.
const MURAL_WALL: Colour = Colour::hex(0x84_5c_40);
/// The mural stage's wing flats.
const WING: Colour = Colour::hex(0xa8_80_58);
/// The mural stage's footlights.
const LAMP: Colour = Colour::hex(0xd8_b0_40);

/// One painted layer's thickness, in metres.
const SCENE_THICKNESS: f32 = 0.005;
/// The gap between successive painted layers, in metres.
const SCENE_PITCH: f32 = 0.01;
/// The whole painted stack's depth in metres: four layers at [`SCENE_PITCH`] with one thickness.
const SCENE_SPAN: f32 = 3.0 * SCENE_PITCH + SCENE_THICKNESS;
/// The three peak apex x fractions of the scene width.
const PEAK_X: [f32; 3] = [0.2, 0.5, 0.8];
/// The three peak apex y fractions of the scene height.
const PEAK_Y: [f32; 3] = [0.75, 0.92, 0.70];
/// A peak's base width as a share of the scene width.
const PEAK_WIDTH: f32 = 0.4;
/// The backdrop's horizontal battens, as y ranges.
const BATTENS: [[f32; 2]; 2] = [[0.05, 0.12], [0.88, 0.95]];
/// The backdrop's upright x centres.
const UPRIGHTS: [f32; 4] = [0.02, 0.35, 0.65, 0.98];
/// An upright's width, as a fraction of the box width.
const UPRIGHT_WIDTH: f32 = 0.015;
/// The wing flats' x ranges.
const WINGS: [[f32; 2]; 2] = [[0.04, 0.10], [0.90, 0.96]];
/// The footlights' x centres.
const FOOTLIGHTS: [f32; 4] = [0.2, 0.4, 0.6, 0.8];
/// A footlight's width, as a fraction of the box width.
const FOOTLIGHT_WIDTH: f32 = 0.04;

impl Recipe for Wall {
    const NAME: &'static str = "wall";
    const FLOOR: u32 = MASSES_FLOOR;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        if p.kind == Kind::Diagonal {
            build_masses(&design(*p), site, m);
            return;
        }
        let Ok(bounds) = site.box3() else {
            return;
        };
        let mut budget = site.budget();
        match p.kind {
            Kind::Backdrop => backdrop(bounds, &mut budget, m),
            Kind::Flat => flat(bounds, p.style.unwrap_or(Style::Olive), &mut budget, m),
            Kind::MuralStage => mural_stage(bounds, &mut budget, m),
            Kind::Diagonal => {}
        }
        // Below one box's triangles, keep a recognisable ten-triangle box so the model still
        // fills its box at the floor.
        if m.bounds().is_none() {
            add_solid(
                m,
                &mut budget,
                taper_box([0.0; 4], false).fit_box(bounds),
                FRAME,
            );
        }
    }

    fn check(p: &Params) -> Result<(), RecipeError> {
        match p.kind {
            Kind::Diagonal => {
                if p.style.is_some() {
                    return Err(RecipeError::invalid("style is only for flat"));
                }
                check_up_to(&design(*p), MASSES).map_err(RecipeError::from)
            }
            Kind::Flat => {
                if p.style.is_none() {
                    return Err(RecipeError::invalid("flat needs a style"));
                }
                Ok(())
            }
            Kind::Backdrop | Kind::MuralStage => {
                if p.style.is_some() {
                    return Err(RecipeError::invalid("style is only for flat"));
                }
                Ok(())
            }
        }
    }
}

/// The design of `p`.
fn design(p: Params) -> BuildingParams {
    match p.kind {
        Kind::Diagonal => diagonal(p.front.unwrap_or(Side::N)),
        Kind::Backdrop | Kind::Flat | Kind::MuralStage => {
            unreachable!("only diagonal has a masses design")
        }
    }
}

/// Four stepped diagonal wall segments, the third carrying the doorway.
fn diagonal(front: Side) -> BuildingParams {
    let wall = Colour::hex(0xa0_9090);
    let doorway = Colour::hex(0xd0_d0d0);
    let masses = vec![
        Mass {
            rect: [0.75, 0.0, 1.0, 0.3],
            h: 1.0,
            ..Mass::default()
        },
        Mass {
            rect: [0.5, 0.2, 0.75, 0.55],
            h: 1.0,
            ..Mass::default()
        },
        Mass {
            rect: [0.25, 0.45, 0.5, 0.8],
            h: 1.0,
            door: Some(doorway),
            door_at: Some([0.3, 0.7, 0.8]),
            ..Mass::default()
        },
        Mass {
            rect: [0.0, 0.7, 0.25, 1.0],
            h: 1.0,
            ..Mass::default()
        },
    ];
    BuildingParams::authored(wall, front, masses)
}

/// Adds a one-solid child to `m` when `budget` can pay it.
fn add_solid(m: &mut Model, budget: &mut Budget, solid: Solid, colour: Colour) {
    let mut child = Model::new();
    child.add(solid, colour, Look::Flat);
    m.try_add(budget, child);
}

/// Adds a closed box from metre corners `lo` to `hi` in `colour`.
fn add_box_m(m: &mut Model, budget: &mut Budget, lo: [f32; 3], hi: [f32; 3], colour: Colour) {
    let Ok(region) = Box3::from_min_max(lo, hi) else {
        return;
    };
    add_solid(m, budget, Solid::box_(region), colour);
}

/// Adds a closed box over box fractions `lo` to `hi` in `colour`.
fn add_box(
    m: &mut Model,
    budget: &mut Budget,
    bounds: Box3,
    lo: [f32; 3],
    hi: [f32; 3],
    colour: Colour,
) {
    add_box_m(m, budget, bounds.point_at(lo), bounds.point_at(hi), colour);
}

/// Adds a triangular prism fitted to the metre box `lo` to `hi`.
fn add_triangle(m: &mut Model, budget: &mut Budget, lo: [f32; 3], hi: [f32; 3], colour: Colour) {
    let solid = prism(PrismSpec {
        sides: 3,
        top_radius: 0.0,
        phase_radians: PI / 2.0,
        side_shading: SideShading::Faceted,
        bottom_cap: BottomCap::Capped,
    })
    .fit(lo, hi);
    add_solid(m, budget, solid, colour);
}

/// Paints the mountain picture over `x0..x1`, `y0..y1`, its back layer at `z`, with layers
/// 0.01 m apart in z and the front-most cap layer last.
fn scene(m: &mut Model, budget: &mut Budget, x0: f32, x1: f32, y0: f32, y1: f32, z: f32) {
    let layer_z = |k: f32| z + k * SCENE_PITCH;
    add_box_m(
        m,
        budget,
        [x0, y0, layer_z(0.0)],
        [x1, y1, layer_z(0.0) + SCENE_THICKNESS],
        SKY,
    );
    let band_top = y0 + 0.25 * (y1 - y0);
    add_box_m(
        m,
        budget,
        [x0, y0, layer_z(1.0)],
        [x1, band_top, layer_z(1.0) + SCENE_THICKNESS],
        BAND,
    );
    let peaks_z = layer_z(2.0);
    let caps_z = layer_z(3.0);
    let width = x1 - x0;
    let height = y1 - y0;
    let base_half = 0.5 * PEAK_WIDTH * width;
    for (&fx, fy) in PEAK_X.iter().zip(PEAK_Y) {
        let cx = x0 + fx * width;
        let apex = y0 + fy * height;
        add_triangle(
            m,
            budget,
            [cx - base_half, band_top, peaks_z],
            [cx + base_half, apex, peaks_z + SCENE_THICKNESS],
            PEAK,
        );
        let cap_base = apex - 0.2 * (apex - band_top);
        let cap_half = base_half * 0.2;
        add_triangle(
            m,
            budget,
            [cx - cap_half, cap_base, caps_z],
            [cx + cap_half, apex, caps_z + SCENE_THICKNESS],
            CAP,
        );
    }
}

/// Builds a painted backdrop with its back frame.
fn backdrop(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let base_z = bounds.max()[2] - SCENE_SPAN;
    scene(
        m,
        budget,
        bounds.min()[0],
        bounds.max()[0],
        bounds.min()[1],
        bounds.max()[1],
        base_z,
    );
    for [y0, y1] in BATTENS {
        add_box(m, budget, bounds, [0.0, y0, 0.0], [1.0, y1, 0.4], FRAME);
    }
    let half = UPRIGHT_WIDTH / 2.0;
    for &x in &UPRIGHTS {
        add_box(
            m,
            budget,
            bounds,
            [x - half, 0.0, 0.0],
            [x + half, 1.0, 0.4],
            FRAME,
        );
    }
}

/// Builds a flat canvas with its frame, back toggle and front trim.
fn flat(bounds: Box3, style: Style, budget: &mut Budget, m: &mut Model) {
    let canvas = match style {
        Style::Olive => OLIVE,
        Style::Brick => BRICK,
    };
    add_box(
        m,
        budget,
        bounds,
        [0.02, 0.02, 0.4],
        [0.98, 0.98, 0.6],
        canvas,
    );
    add_box(m, budget, bounds, [0.0, 0.0, 0.3], [1.0, 0.02, 0.7], FRAME);
    add_box(m, budget, bounds, [0.0, 0.98, 0.3], [1.0, 1.0, 0.7], FRAME);
    add_box(
        m,
        budget,
        bounds,
        [0.0, 0.02, 0.3],
        [0.02, 0.98, 0.7],
        FRAME,
    );
    add_box(
        m,
        budget,
        bounds,
        [0.98, 0.02, 0.3],
        [1.0, 0.98, 0.7],
        FRAME,
    );
    add_box(m, budget, bounds, [0.0, 0.45, 0.0], [1.0, 0.52, 0.4], FRAME);
    add_box(m, budget, bounds, [0.48, 0.0, 0.0], [0.52, 1.0, 0.4], FRAME);
    add_box(m, budget, bounds, [0.0, 0.30, 0.6], [1.0, 0.34, 1.0], TRIM);
    add_box(m, budget, bounds, [0.0, 0.02, 0.6], [1.0, 0.08, 1.0], TRIM);
}

/// Builds a small mural stage: the painted wall at z = 0, the open front, lip and footlights at z = 1.
fn mural_stage(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    add_box(m, budget, bounds, [0.0, 0.0, 0.0], [1.0, 0.30, 1.0], STAGE);
    add_box(
        m,
        budget,
        bounds,
        [0.0, 0.30, 0.94],
        [1.0, 0.36, 1.0],
        STAGE,
    );
    add_box(
        m,
        budget,
        bounds,
        [0.0, 0.0, 0.0],
        [1.0, 1.0, 0.12],
        MURAL_WALL,
    );
    let wall_face = bounds.point_at([0.0, 0.0, 0.12]);
    let x0 = bounds.point_at([0.04, 0.0, 0.0])[0];
    let x1 = bounds.point_at([0.96, 0.0, 0.0])[0];
    let y0 = bounds.point_at([0.0, 0.36, 0.0])[1];
    let y1 = bounds.point_at([0.0, 0.98, 0.0])[1];
    scene(m, budget, x0, x1, y0, y1, wall_face[2]);
    for [x0, x1] in WINGS {
        add_box(m, budget, bounds, [x0, 0.30, 0.12], [x1, 0.80, 0.45], WING);
    }
    let half = FOOTLIGHT_WIDTH / 2.0;
    for &x in &FOOTLIGHTS {
        add_box(
            m,
            budget,
            bounds,
            [x - half, 0.36, 0.94],
            [x + half, 0.40, 1.0],
            LAMP,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{CheckOpts, check_recipe, recipe_case};
    use stunt_core::world::OpenModelMesh;

    #[test]
    fn wall_fills_its_box_within_its_budget() {
        let cases = [
            recipe_case("diagonal", r#"{ kind = "diagonal", front = "n" }"#),
            recipe_case("diagonal-default-front", r#"{ kind = "diagonal" }"#),
            recipe_case("backdrop", r#"{ kind = "backdrop" }"#),
            recipe_case("flat-olive", r#"{ kind = "flat", style = "olive" }"#),
            recipe_case("flat-brick", r#"{ kind = "flat", style = "brick" }"#),
            recipe_case("mural-stage", r#"{ kind = "mural_stage" }"#),
        ];
        check_recipe::<Wall>(
            &cases,
            &[
                (26, 0),
                (20, 1),
                (100, 2000),
                (2500, 1),
                (30, 1),
                (4, 0),
                (123, 0),
            ],
            CheckOpts {
                fit: Wall::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn wall_design_validates_under_the_masses_cap() {
        check_up_to(
            &design(Params {
                kind: Kind::Diagonal,
                front: Some(Side::N),
                style: None,
            }),
            MASSES,
        )
        .unwrap();
    }

    /// A parsed TOML row value.
    fn row(text: &str) -> toml::Value {
        toml::from_str::<toml::Value>(&format!("p = {text}"))
            .expect("TOML row")
            .get("p")
            .cloned()
            .expect("row value")
    }

    /// A site of `size` with a large budget and seed zero.
    fn site(size: [f32; 3]) -> Site {
        Site {
            size,
            seed: 0,
            budget: 2000,
        }
    }

    /// The mesh of `params` built directly into its box.
    fn mesh(params: Params, site: &Site) -> OpenModelMesh {
        let mut m = Model::new();
        Wall::build(&params, site, &mut m);
        m.finish_with(site.size, Wall::FIT)
    }

    #[test]
    fn a_flat_needs_a_style_and_nothing_else_takes_one() {
        for good in [
            r#"{ kind = "flat", style = "olive" }"#,
            r#"{ kind = "flat", style = "brick" }"#,
            r#"{ kind = "diagonal" }"#,
            r#"{ kind = "diagonal", front = "n" }"#,
            r#"{ kind = "backdrop" }"#,
            r#"{ kind = "mural_stage" }"#,
        ] {
            check_row("wall", row(good)).unwrap_or_else(|err| panic!("{good}: {err}"));
        }
        for bad in [
            r#"{ kind = "flat" }"#,
            r#"{ kind = "diagonal", style = "olive" }"#,
            r#"{ kind = "backdrop", style = "brick" }"#,
            r#"{ kind = "mural_stage", style = "olive" }"#,
            r#"{ kind = "flat", style = "tan" }"#,
        ] {
            let err = check_row("wall", row(bad)).expect_err(bad);
            assert!(err.to_string().contains("wall"), "{bad}: {err}");
            assert!(err.to_string().contains("style"), "{bad}: {err}");
        }
    }

    /// The z extent of `mesh`'s corners whose colour is `colour`.
    fn colour_z(mesh: &OpenModelMesh, colour: Colour) -> Vec<f32> {
        let mut out = Vec::new();
        for (index, (corners, _)) in mesh.triangles.iter().enumerate() {
            let Some(colours) = mesh.corner_colours.get(index) else {
                continue;
            };
            if colours.contains(&colour.0) {
                out.extend(corners.iter().map(|p| p[2]));
            }
        }
        out
    }

    /// The normalised z fraction of a world z in a box `depth` deep centred on zero.
    fn z_fraction(z: f32, depth: f32) -> f32 {
        (z + depth / 2.0) / depth
    }

    #[test]
    fn the_backdrop_paints_its_scene_in_front_of_its_frame() {
        let size = [12.0, 4.68, 0.1];
        let params = Params {
            kind: Kind::Backdrop,
            front: None,
            style: None,
        };
        let mesh = mesh(params, &site(size));
        let depth = size[2];
        for colour in [SKY, PEAK, BAND] {
            let zs = colour_z(&mesh, colour);
            assert!(!zs.is_empty(), "scene colour {colour:?} present");
            for z in zs {
                let f = z_fraction(z, depth);
                assert!(f >= 0.6 - 1e-4, "scene z fraction {f} before 0.6");
            }
        }
        let frame = colour_z(&mesh, FRAME);
        assert!(!frame.is_empty(), "frame present");
        for z in frame {
            let f = z_fraction(z, depth);
            assert!(f <= 0.4 + 1e-4, "frame z fraction {f} past 0.4");
        }
    }

    #[test]
    fn the_stage_wall_is_tall_at_the_back_only() {
        let size = [4.0, 4.0, 4.0];
        let params = Params {
            kind: Kind::MuralStage,
            front: None,
            style: None,
        };
        let mesh = mesh(params, &site(size));
        let height = size[1];
        let depth = size[2];
        let mut tall = 0;
        for (corners, _) in &mesh.triangles {
            for p in corners {
                let y = p[1] / height;
                if y > 0.9 {
                    tall += 1;
                    let z = z_fraction(p[2], depth);
                    assert!(z <= 0.15, "tall corner at y {y} has z {z}");
                }
            }
        }
        assert!(tall > 0, "the stage wall rises above 0.9");
    }

    #[test]
    fn each_new_kind_is_x_long() {
        let cases = [
            (Kind::Backdrop, None),
            (Kind::Flat, Some(Style::Olive)),
            (Kind::MuralStage, None),
        ];
        let site = site([16.0, 6.0, 4.0]);
        for (kind, style) in cases {
            let params = Params {
                kind,
                front: None,
                style,
            };
            let mut m = Model::new();
            Wall::build(&params, &site, &mut m);
            let bounds = m.bounds().expect("geometry");
            assert!(
                bounds.width() > bounds.length(),
                "{kind:?}: width {} is not longer than depth {}",
                bounds.width(),
                bounds.length()
            );
        }
    }
}
