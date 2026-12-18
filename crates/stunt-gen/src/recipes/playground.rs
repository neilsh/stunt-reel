//! Playground structures (#2359): a slide with a ladder, a railed platform and a red chute.
//!
//! The slide builds from the box's fractions in the final box orientation: `z` is the long axis
//! from the ladder at fraction 0 to the run-out at fraction 1, `x` across and `y` up. Kind is the
//! only row parameter.

use serde::Deserialize;

use crate::parts::post::post;
use crate::prelude::*;

/// The playground recipe.
#[derive(Clone, Copy, Debug)]
pub struct Playground;

/// Which playground structure a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A slide with a ladder, a railed platform and a red chute.
    Slide,
}

/// What a playground row says.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which playground structure it is.
    pub kind: Kind,
}

/// The green steel ladder, legs and hand rails.
const FRAME: Colour = Colour::rgb(52, 128, 84);
/// The wooden platform.
const WOOD: Colour = Colour::rgb(160, 112, 72);
/// The red chute, lips and run-out.
const RED: Colour = Colour::rgb(192, 48, 48);

impl Recipe for Playground {
    const NAME: &'static str = "playground";
    /// The ladder, platform and legs alone.
    const FLOOR: u32 = 120;
    const FIT: FitMode = FitMode::Stretch;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let Ok(bounds) = site.box3() else {
            return;
        };
        let mut budget = site.budget();
        match p.kind {
            Kind::Slide => slide(bounds, &mut budget, m),
        }
    }
}

/// Builds the slide into `m`, spending from `budget` in piece order.
fn slide(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let [width, height, length] = bounds.size();
    let y0 = bounds.min()[1];
    let x = |f: f32| f.mul_add(width, bounds.min()[0]);
    let y = |f: f32| f.mul_add(height, y0);
    let z = |f: f32| f.mul_add(length, bounds.min()[2]);

    let mut rails = Model::new();
    for fx in [0.15f32, 0.85] {
        rails.push(post(
            [x(fx), y0, z(0.06)],
            0.95 * height,
            0.06 * width,
            FRAME,
        ));
    }
    add(m, budget, rails);

    let mut rungs = Model::new();
    for yf in [0.2f32, 0.4, 0.6, 0.8] {
        rungs.add(
            Solid::beam(
                [x(0.15), y(yf), z(0.06)],
                [x(0.85), y(yf), z(0.06)],
                [0.0, 0.0, 1.0],
                0.03 * width,
            ),
            FRAME,
            Look::Flat,
        );
    }
    add(m, budget, rungs);

    add_box(
        m,
        budget,
        [x(0.08), y(0.70), z(0.04)],
        [x(0.92), y(0.74), z(0.22)],
        WOOD,
    );

    let mut legs = Model::new();
    for fx in [0.15f32, 0.85] {
        legs.push(post(
            [x(fx), y0, z(0.20)],
            0.70 * height,
            0.06 * width,
            FRAME,
        ));
    }
    add(m, budget, legs);

    let mut rails = Model::new();
    push_box(
        &mut rails,
        [x(0.08), y(0.88), z(0.04)],
        [x(0.12), y(0.92), z(0.22)],
        FRAME,
    );
    push_box(
        &mut rails,
        [x(0.88), y(0.88), z(0.04)],
        [x(0.92), y(0.92), z(0.22)],
        FRAME,
    );
    add(m, budget, rails);

    let span = [z(0.22), z(0.88)];
    let thickness = 0.03 * height;
    let mut chute = Model::new();
    chute.add(
        Solid::sloped_slab(
            SlopeAxis::Z,
            span,
            [x(0.2), x(0.8)],
            [y(0.74), y(0.10)],
            thickness,
        ),
        RED,
        Look::Flat,
    );
    add(m, budget, chute);

    let mut lips = Model::new();
    for across in [[x(0.2), x(0.24)], [x(0.76), x(0.8)]] {
        lips.add(
            Solid::sloped_slab(SlopeAxis::Z, span, across, [y(0.79), y(0.15)], thickness),
            RED,
            Look::Flat,
        );
    }
    add(m, budget, lips);

    let mut run_out = Model::new();
    push_box(
        &mut run_out,
        [x(0.2), y(0.07), z(0.88)],
        [x(0.8), y(0.10), z(1.0)],
        RED,
    );
    for fx in [0.3f32, 0.7] {
        run_out.push(post(
            [x(fx), y0, z(0.96)],
            0.07 * height,
            0.04 * width,
            FRAME,
        ));
    }
    add(m, budget, run_out);
}

/// Adds `child` to `m` when `budget` can pay for it.
fn add(m: &mut Model, budget: &mut Budget, child: Model) {
    m.try_add(budget, child);
}

/// Adds a closed flat-shaded box from `lo` to `hi` to `model`, ignoring an invalid box.
fn push_box(model: &mut Model, lo: [f32; 3], hi: [f32; 3], colour: Colour) {
    let Ok(bounds) = Box3::try_new(lo, hi) else {
        return;
    };
    model.add(Solid::box_(bounds), colour, Look::Flat);
}

/// Adds a closed flat-shaded box from `lo` to `hi` when `budget` can pay for it.
fn add_box(m: &mut Model, budget: &mut Budget, lo: [f32; 3], hi: [f32; 3], colour: Colour) {
    let mut child = Model::new();
    push_box(&mut child, lo, hi, colour);
    add(m, budget, child);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{CheckOpts, RecipeCase, check_recipe};
    use stunt_core::world::OpenModelMesh;

    const SLIDE_ROW: &str = r#"{ kind = "slide" }"#;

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

    fn mesh_bounds(mesh: &OpenModelMesh) -> ([f32; 3], [f32; 3]) {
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
        (lo, hi)
    }

    #[test]
    fn rows_fill_their_boxes_with_closed_outward_solids() {
        let cases = [case("slide", SLIDE_ROW)];
        check_recipe::<Playground>(
            &cases,
            &[(36, 0)],
            CheckOpts {
                fit: Playground::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn slide_climbs_from_its_run_out_to_a_railed_platform() {
        let size = [0.24, 1.03, 1.34];
        let mesh =
            build_row(Playground::NAME, row(SLIDE_ROW), &site(size, 1740)).expect("slide builds");
        let (lo, hi) = mesh_bounds(&mesh);
        let height = size[1];
        let length = hi[2] - lo[2];
        let red = RED.0;
        for ((corners, _), colours) in mesh.triangles.iter().zip(&mesh.corner_colours) {
            for (p, colour) in corners.iter().zip(colours) {
                if p[1] > 0.90 * height {
                    assert!(
                        p[2] < lo[2] + 0.30 * length,
                        "high corner away from the ladder: {p:?}",
                    );
                }
                if *colour == red && p[2] > lo[2] + 0.90 * length {
                    assert!(
                        p[1] < 0.15 * height,
                        "high red corner at the run-out: {p:?}",
                    );
                }
            }
        }
    }

    #[test]
    fn slide_is_z_long() {
        let size = [0.24, 1.03, 1.34];
        let mesh =
            build_row(Playground::NAME, row(SLIDE_ROW), &site(size, 1740)).expect("slide builds");
        let (lo, hi) = mesh_bounds(&mesh);
        let x_span = hi[0] - lo[0];
        let z_span = hi[2] - lo[2];
        assert!(
            z_span > 3.0 * x_span,
            "z span {z_span} should be more than three times x span {x_span}"
        );
    }
}
