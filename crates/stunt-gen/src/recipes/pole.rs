//! Pole props (#2341): a four-way traffic light, a globe lamp, a siren, a street lamp and a
//! utility pole.
//!
//! Each kind builds from simple closed boxes and the shared [`post`] and [`cable`] parts in the
//! final box orientation; `features` add the siren's wires or the utility pole's transformer.

use serde::Deserialize;

use crate::parts::cable::cable;
use crate::parts::post::post;
use crate::prelude::*;
use crate::solid::ball;

/// The pole recipe.
#[derive(Clone, Copy, Debug)]
pub struct Pole;

/// Which pole prop a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A four-way traffic light on a green pole.
    TrafficLight,
    /// A globe lamp on a dark pedestal.
    GlobeLamp,
    /// A siren drum with two horns and optional wires.
    Siren,
    /// A street lamp with an arm and a night-lit head.
    StreetLamp,
    /// A utility pole with two crossarms and an optional transformer.
    UtilityPole,
}

/// A feature some pole kinds add.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Feature {
    /// Two wires from the siren pole to the box ends.
    Wires,
    /// A grey transformer drum hung on the utility pole's `-z` side.
    Transformer,
}

/// What a pole row says.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which pole prop it is.
    pub kind: Kind,
    /// The extra features its kind draws.
    #[serde(default)]
    pub features: Vec<Feature>,
}

/// The traffic light's green pole, foot and backing plates.
const POLE_GREEN: Colour = Colour::rgb(0x50, 0x6a, 0x5c);
/// The traffic light's dark head and housings.
const HEAD_DARK: Colour = Colour::rgb(0x1c, 0x1c, 0x1c);
/// The traffic light's top red lamp.
const LAMP_RED: Colour = Colour::rgb(0xd0, 0x20, 0x20);
/// The traffic light's middle amber lamp.
const LAMP_AMBER: Colour = Colour::rgb(0xd8, 0xa0, 0x40);
/// The traffic light's bottom green lamp.
const LAMP_GREEN: Colour = Colour::rgb(0x30, 0xa0, 0x40);
/// The globe lamp's dark base, step, pole and collar.
const GLOBE_DARK: Colour = Colour::rgb(0x20, 0x20, 0x20);
/// The globe lamp's pale globe.
const GLOBE_PALE: Colour = Colour::rgb(0xf4, 0xec, 0xd8);
/// The siren's grey pole.
const SIREN_POLE: Colour = Colour::rgb(0x8c, 0x90, 0x90);
/// The siren's crimson drum.
const SIREN_DRUM: Colour = Colour::rgb(0xb0, 0x20, 0x30);
/// The siren's grey horns.
const SIREN_HORN: Colour = Colour::rgb(0x9a, 0xa0, 0xa0);
/// The siren's dark wires.
const SIREN_WIRE: Colour = Colour::rgb(0x40, 0x40, 0x40);
/// The siren's pale insulators.
const SIREN_INSULATOR: Colour = Colour::rgb(0xe0, 0xe0, 0xe0);
/// The street lamp's dark base.
const STREET_BASE: Colour = Colour::rgb(0x5a, 0x5a, 0x5a);
/// The street lamp's steel pole and arm.
const STREET_STEEL: Colour = Colour::rgb(0x8c, 0x90, 0x94);
/// The street lamp's night-lit head.
const STREET_HEAD: Colour = Colour::rgb(0xf0, 0xec, 0xd8);
/// The utility pole's brown pole and step bolts.
const UTILITY_WOOD: Colour = Colour::rgb(0x68, 0x40, 0x2c);
/// The utility pole's brown crossarms.
const UTILITY_ARM: Colour = Colour::rgb(0x7a, 0x48, 0x34);
/// The utility pole's pale insulators.
const UTILITY_INSULATOR: Colour = Colour::rgb(0xe0, 0xe0, 0xd8);
/// The utility pole's grey transformer.
const UTILITY_TRANSFORMER: Colour = Colour::rgb(0x8c, 0x90, 0x94);

/// The night-lit palette index shared by the globe and street lamp heads.
const LAMP_INDEX: u8 = 218;

impl Recipe for Pole {
    const NAME: &'static str = "pole";
    const FLOOR: u32 = 120;
    const FIT: FitMode = FitMode::Stretch;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let Ok(bounds) = site.box3() else {
            return;
        };
        let mut budget = site.budget();
        let wires = p.features.contains(&Feature::Wires);
        let transformer = p.features.contains(&Feature::Transformer);
        match p.kind {
            Kind::TrafficLight => traffic_light(bounds, &mut budget, m),
            Kind::GlobeLamp => globe_lamp(bounds, site.detail(), &mut budget, m),
            Kind::Siren => siren(bounds, site.detail(), &mut budget, m, wires),
            Kind::StreetLamp => street_lamp(bounds, &mut budget, m),
            Kind::UtilityPole => utility_pole(bounds, &mut budget, m, transformer),
        }
    }

    fn check(p: &Params) -> Result<(), RecipeError> {
        if p.features.contains(&Feature::Wires) && p.kind != Kind::Siren {
            return Err(RecipeError::invalid("wires are only for a siren pole"));
        }
        if p.features.contains(&Feature::Transformer) && p.kind != Kind::UtilityPole {
            return Err(RecipeError::invalid(
                "a transformer is only for a utility pole",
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

/// Adds a box centred at `centre` with the given half extents when it has volume and fits budget.
fn add_centred_box(
    m: &mut Model,
    budget: &mut Budget,
    centre: [f32; 3],
    half: [f32; 3],
    colour: Colour,
) {
    add_box(
        m,
        budget,
        [
            centre[0] - half[0],
            centre[1] - half[1],
            centre[2] - half[2],
        ],
        [
            centre[0] + half[0],
            centre[1] + half[1],
            centre[2] + half[2],
        ],
        colour,
    );
}

/// Builds the four-way traffic light into `m`.
fn traffic_light(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let [width, height, length] = bounds.size();
    let min_half = width.min(length);
    let [cx, y0, cz] = at(bounds, [0.5, 0.0, 0.5]);
    let foot_half = 0.30 * min_half;
    let foot_top = at(bounds, [0.5, 0.03, 0.5])[1];
    add_box(
        m,
        budget,
        [cx - foot_half, y0, cz - foot_half],
        [cx + foot_half, foot_top, cz + foot_half],
        POLE_GREEN,
    );
    add(
        m,
        budget,
        post([cx, y0, cz], 0.74 * height, 0.10 * min_half, POLE_GREEN),
    );
    let head_y0 = 0.74;
    let head_y1 = 1.0;
    add_box(
        m,
        budget,
        at(bounds, [0.3, head_y0, 0.3]),
        at(bounds, [0.7, head_y1, 0.7]),
        HEAD_DARK,
    );
    for sign in [-1.0f32, 1.0] {
        traffic_light_face(bounds, budget, m, true, sign, head_y0, head_y1);
    }
    for sign in [-1.0f32, 1.0] {
        traffic_light_face(bounds, budget, m, false, sign, head_y0, head_y1);
    }
}

/// Builds one housing, backing plate and three lamps on a traffic light's face.
fn traffic_light_face(
    bounds: Box3,
    budget: &mut Budget,
    m: &mut Model,
    along_x: bool,
    sign: f32,
    y0: f32,
    y1: f32,
) {
    let face = if sign > 0.0 { 0.7 } else { 0.3 };
    let outer = face + sign * 0.12;
    let plate_outer = outer + sign * 0.02;
    let lamp_outer = plate_outer + sign * 0.02;
    let interval = |a: f32, b: f32| (a.min(b), a.max(b));
    let (h0, h1) = interval(outer, face);
    let (p0, p1) = interval(plate_outer, outer);
    let (l0, l1) = interval(lamp_outer, plate_outer);
    let corner = |axis0: f32, axis1: f32, across0: f32, across1: f32, ylo: f32, yhi: f32| {
        if along_x {
            (
                at(bounds, [axis0, ylo, across0]),
                at(bounds, [axis1, yhi, across1]),
            )
        } else {
            (
                at(bounds, [across0, ylo, axis0]),
                at(bounds, [across1, yhi, axis1]),
            )
        }
    };
    let (lo, hi) = corner(h0, h1, 0.32, 0.68, y0, y1);
    add_box(m, budget, lo, hi, HEAD_DARK);
    let plate_y0 = y0 + 0.02;
    let plate_y1 = y1 - 0.02;
    let (lo, hi) = corner(p0, p1, 0.30, 0.70, plate_y0, plate_y1);
    add_box(m, budget, lo, hi, POLE_GREEN);
    let span = y1 - y0;
    let lamp_h = 0.22 * span;
    for (height, colour) in [(0.80f32, LAMP_RED), (0.55, LAMP_AMBER), (0.30, LAMP_GREEN)] {
        let centre = y0 + height * span;
        let (lo, hi) = corner(
            l0,
            l1,
            0.43,
            0.57,
            centre - lamp_h / 2.0,
            centre + lamp_h / 2.0,
        );
        add_box(m, budget, lo, hi, colour);
    }
}

/// Builds the globe lamp into `m`.
fn globe_lamp(bounds: Box3, detail: Detail, budget: &mut Budget, m: &mut Model) {
    let [width, height, length] = bounds.size();
    let min_half = width.min(length);
    let [cx, y0, cz] = at(bounds, [0.5, 0.0, 0.5]);
    let base_half = 0.50 * min_half;
    add_box(
        m,
        budget,
        [cx - base_half, y0, cz - base_half],
        [
            cx + base_half,
            at(bounds, [0.5, 0.04, 0.5])[1],
            cz + base_half,
        ],
        GLOBE_DARK,
    );
    let step_half = 0.32 * min_half;
    add_box(
        m,
        budget,
        [
            cx - step_half,
            at(bounds, [0.5, 0.04, 0.5])[1],
            cz - step_half,
        ],
        [
            cx + step_half,
            at(bounds, [0.5, 0.08, 0.5])[1],
            cz + step_half,
        ],
        GLOBE_DARK,
    );
    add(
        m,
        budget,
        post([cx, y0, cz], 0.86 * height, 0.06 * min_half, GLOBE_DARK),
    );
    let collar_half = 0.12 * min_half;
    add_box(
        m,
        budget,
        [
            cx - collar_half,
            at(bounds, [0.5, 0.86, 0.5])[1],
            cz - collar_half,
        ],
        [
            cx + collar_half,
            at(bounds, [0.5, 0.88, 0.5])[1],
            cz + collar_half,
        ],
        GLOBE_DARK,
    );
    let radius = 0.22 * width;
    let centre_y = at(bounds, [0.5, 0.93, 0.5])[1].min(bounds.max()[1] - radius);
    let centre = [cx, centre_y, cz];
    let Ok(globe_box) = Box3::try_new(
        [cx - radius, centre_y - radius, cz - radius],
        [cx + radius, centre_y + radius, cz + radius],
    ) else {
        return;
    };
    let mut child = Model::new();
    child.add(
        ball(detail.ball_tier).fit_box(globe_box),
        GLOBE_PALE,
        Look::NightLit,
    );
    child.lamp(centre, LAMP_INDEX);
    add(m, budget, child);
}

/// Builds the siren into `m`, with its wires when `wires`.
fn siren(bounds: Box3, detail: Detail, budget: &mut Budget, m: &mut Model, wires: bool) {
    let [_, height, length] = bounds.size();
    let [cx, _, _] = at(bounds, [0.5, 0.0, 0.5]);
    let pole_half = 0.03 * length;
    add(
        m,
        budget,
        post(
            at(bounds, [0.5, 0.0, 0.45]),
            0.82 * height,
            pole_half,
            SIREN_POLE,
        ),
    );
    let drum_side = 0.10 * height;
    let drum_y = at(bounds, [0.5, 0.88, 0.5])[1];
    let drum_z0 = at(bounds, [0.5, 0.0, 0.35])[2];
    let drum_z1 = at(bounds, [0.5, 0.0, 0.55])[2];
    add_centred_box(
        m,
        budget,
        [cx, drum_y, f32::midpoint(drum_z0, drum_z1)],
        [drum_side / 2.0, drum_side / 2.0, (drum_z1 - drum_z0) / 2.0],
        SIREN_DRUM,
    );
    let narrow = 0.10 * height;
    let wide = 0.18 * height;
    for (inner_f, mid_f, mouth_f) in [(0.351f32, 0.25f32, 0.15f32), (0.549, 0.65, 0.75)] {
        let inner_z = at(bounds, [0.5, 0.0, inner_f])[2];
        let mid_z = at(bounds, [0.5, 0.0, mid_f])[2];
        let mouth_z = at(bounds, [0.5, 0.0, mouth_f])[2];
        add_centred_box(
            m,
            budget,
            [cx, drum_y, f32::midpoint(mid_z, inner_z)],
            [narrow / 2.0, narrow / 2.0, (inner_z - mid_z).abs() / 2.0],
            SIREN_HORN,
        );
        add_centred_box(
            m,
            budget,
            [cx, drum_y, f32::midpoint(mid_z, mouth_z)],
            [wide / 2.0, wide / 2.0, (mouth_z - mid_z).abs() / 2.0],
            SIREN_HORN,
        );
    }
    if wires {
        let start = at(bounds, [0.5, 0.86, 0.45]);
        let left = at(bounds, [0.0, 0.86, 0.45]);
        let right = at(bounds, [1.0, 0.86, 0.45]);
        let sag = 0.02 * height;
        let half = (0.004 * height).max(0.01);
        add(m, budget, cable(start, left, sag, half, detail, SIREN_WIRE));
        add(
            m,
            budget,
            cable(start, right, sag, half, detail, SIREN_WIRE),
        );
        let half_side = 0.01 * height;
        let clamp_axis = |value: f32, lo: f32, hi: f32| {
            if hi - lo > 2.0 * half_side {
                value.clamp(lo + half_side, hi - half_side)
            } else {
                f32::midpoint(lo, hi)
            }
        };
        for end_fraction in [0.0f32, 1.0] {
            let end = at(bounds, [end_fraction, 0.86, 0.45]);
            let centre = [
                clamp_axis(end[0], bounds.min()[0], bounds.max()[0]),
                clamp_axis(end[1], bounds.min()[1], bounds.max()[1]),
                clamp_axis(end[2], bounds.min()[2], bounds.max()[2]),
            ];
            add_centred_box(m, budget, centre, [half_side; 3], SIREN_INSULATOR);
        }
    }
}

/// Builds the street lamp into `m`: the pole stands at one corner and its arm runs diagonally to
/// the opposite one, so the model fills the box it is stretched to.
fn street_lamp(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let [width, height, length] = bounds.size();
    let min_side = width.min(length);
    let [px, y0, pz] = at(bounds, [0.1, 0.0, 0.1]);
    let base_half = 0.08 * min_side;
    add_box(
        m,
        budget,
        [px - base_half, y0, pz - base_half],
        [
            px + base_half,
            at(bounds, [0.1, 0.05, 0.1])[1],
            pz + base_half,
        ],
        STREET_BASE,
    );
    add(
        m,
        budget,
        post([px, y0, pz], 0.95 * height, 0.03 * min_side, STREET_STEEL),
    );
    let arm_start = at(bounds, [0.1, 0.93, 0.1]);
    let arm_end = at(bounds, [0.9, 0.99, 0.9]);
    let mut arm = Model::new();
    arm.add(
        Solid::beam(arm_start, arm_end, [0.7, 0.0, -0.7], 0.015 * height),
        STREET_STEEL,
        Look::Flat,
    );
    add(m, budget, arm);
    let [head_x, _, head_z] = at(bounds, [0.9, 0.0, 0.9]);
    let head_half = 0.07 * min_side;
    let head_h = 0.04 * height;
    let head_y = at(bounds, [0.5, 0.985, 0.5])[1].min(bounds.max()[1] - head_h / 2.0);
    let Ok(head_box) = Box3::try_new(
        [
            head_x - head_half,
            head_y - head_h / 2.0,
            head_z - head_half,
        ],
        [
            (head_x + head_half).min(bounds.max()[0]),
            head_y + head_h / 2.0,
            (head_z + head_half).min(bounds.max()[2]),
        ],
    ) else {
        return;
    };
    let mut child = Model::new();
    child.add(Solid::box_(head_box), STREET_HEAD, Look::NightLit);
    child.lamp([head_x, head_y, head_z], LAMP_INDEX);
    add(m, budget, child);
}

/// Builds the utility pole into `m`, with its transformer when `transformer`.
fn utility_pole(bounds: Box3, budget: &mut Budget, m: &mut Model, transformer: bool) {
    let [width, height, length] = bounds.size();
    let min_half = width.min(length);
    let [cx, y0, cz] = at(bounds, [0.5, 0.0, 0.5]);
    let pole_half = 0.18 * min_half;
    add(
        m,
        budget,
        post([cx, y0, cz], height, pole_half, UTILITY_WOOD),
    );
    for arm_y in [0.88f32, 0.80] {
        crossarm(bounds, budget, m, arm_y, 0.8);
    }
    let bolt_w = 0.04 * width;
    let bolt_d = 0.03 * width;
    let bolt_h = 0.02 * height;
    let z_face = cz - pole_half;
    let z_lo = (z_face - bolt_d).max(bounds.min()[2]);
    let z_hi = z_face.min(bounds.max()[2]);
    for bolt_y in [0.30f32, 0.43, 0.57, 0.70] {
        let y_lo = at(bounds, [0.5, bolt_y, 0.5])[1];
        add_box(
            m,
            budget,
            [cx - bolt_w / 2.0, y_lo, z_lo],
            [cx + bolt_w / 2.0, y_lo + bolt_h, z_hi],
            UTILITY_WOOD,
        );
    }
    if transformer {
        let radius = 0.12 * width;
        let box_w = 0.24 * width;
        let y_lo = at(bounds, [0.5, 0.62, 0.5])[1];
        let y_hi = at(bounds, [0.5, 0.74, 0.5])[1];
        let z_half = 0.07 * length;
        let wanted_z = cz - pole_half - radius;
        let z_min = bounds.min()[2] + z_half;
        let z_max = bounds.max()[2] - z_half;
        let z_centre = if z_min <= z_max {
            wanted_z.clamp(z_min, z_max)
        } else {
            cz
        };
        add_box(
            m,
            budget,
            [cx - box_w / 2.0, y_lo, z_centre - z_half],
            [cx + box_w / 2.0, y_hi, z_centre + z_half],
            UTILITY_TRANSFORMER,
        );
    }
}

/// Adds one utility-pole crossarm of full width share `length_share` at bottom fraction `y`, with
/// its three insulators standing on top.
fn crossarm(bounds: Box3, budget: &mut Budget, m: &mut Model, y: f32, length_share: f32) {
    let [width, height, length] = bounds.size();
    let [cx, _, cz] = at(bounds, [0.5, 0.0, 0.5]);
    let half_x = 0.5 * length_share * width;
    let arm_h = 0.03 * height;
    let arm_d = 0.05 * length;
    let y_lo = at(bounds, [0.5, y, 0.5])[1];
    add_box(
        m,
        budget,
        [cx - half_x, y_lo, cz - arm_d / 2.0],
        [cx + half_x, y_lo + arm_h, cz + arm_d / 2.0],
        UTILITY_ARM,
    );
    let side = 0.03 * height;
    let arm_top = y_lo + arm_h;
    for x_fraction in [0.12f32, 0.5, 0.88] {
        let x = at(bounds, [x_fraction, 0.0, 0.5])[0];
        add_centred_box(
            m,
            budget,
            [x, arm_top + side / 2.0, cz],
            [side / 2.0; 3],
            UTILITY_INSULATOR,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{CheckOpts, RecipeCase, check_recipe};
    use stunt_core::world::{OpenModelMesh, is_night_face};

    const TRAFFIC_LIGHT_ROW: &str = r#"{ kind = "traffic_light" }"#;
    const STREET_LAMP_ROW: &str = r#"{ kind = "street_lamp" }"#;
    const GLOBE_LAMP_ROW: &str = r#"{ kind = "globe_lamp" }"#;
    const UTILITY_POLE_ROW: &str = r#"{ kind = "utility_pole" }"#;
    const UTILITY_POLE_TRANSFORMER_ROW: &str =
        r#"{ kind = "utility_pole", features = ["transformer"] }"#;
    const SIREN_ROW: &str = r#"{ kind = "siren" }"#;
    const SIREN_WIRES_ROW: &str = r#"{ kind = "siren", features = ["wires"] }"#;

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
            case("traffic-light", TRAFFIC_LIGHT_ROW),
            case("street-lamp", STREET_LAMP_ROW),
            case("globe-lamp", GLOBE_LAMP_ROW),
            case("utility-pole", UTILITY_POLE_ROW),
            case("utility-pole-transformer", UTILITY_POLE_TRANSFORMER_ROW),
            case("siren", SIREN_WIRES_ROW),
        ];
        check_recipe::<Pole>(
            &cases,
            &[(1803, 0), (102, 0), (80, 0), (58, 0), (68, 0), (76, 0)],
            CheckOpts {
                fit: Pole::FIT,
                closed_solids: true,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn a_feature_its_kind_does_not_draw_is_rejected() {
        for bad in [
            r#"{ kind = "traffic_light", features = ["wires"] }"#,
            r#"{ kind = "siren", features = ["transformer"] }"#,
            "{}",
            r#"{ kind = "street_lamp", rise = 1.0 }"#,
        ] {
            let err = check_row(Pole::NAME, row(bad)).expect_err(bad);
            assert!(err.to_string().contains(Pole::NAME), "{bad}: {err}");
        }
    }

    #[test]
    fn the_traffic_light_head_faces_four_ways() {
        let size = [1.0, 5.0, 1.0];
        let mesh = build_row(Pole::NAME, row(TRAFFIC_LIGHT_ROW), &site(size, 1800))
            .expect("traffic light builds");
        let red = corners_with(&mesh, [0xd0, 0x20, 0x20]);
        assert!(!red.is_empty(), "red lamp corners");
        let (lo, hi) = mesh_bounds(&mesh);
        assert!(
            red.iter().any(|p| p[0] < lo[0] + 0.15 * size[0]),
            "-x head red lamp: {red:?}"
        );
        assert!(
            red.iter().any(|p| p[0] > hi[0] - 0.15 * size[0]),
            "+x head red lamp: {red:?}"
        );
        assert!(
            red.iter().any(|p| p[2] < lo[2] + 0.15 * size[2]),
            "-z head red lamp: {red:?}"
        );
        assert!(
            red.iter().any(|p| p[2] > hi[2] - 0.15 * size[2]),
            "+z head red lamp: {red:?}"
        );
    }

    #[test]
    fn the_globe_is_lit() {
        let mesh = build_row(
            Pole::NAME,
            row(GLOBE_LAMP_ROW),
            &site([0.36, 1.5, 0.36], 800),
        )
        .expect("globe lamp builds");
        assert!(
            mesh.triangles
                .iter()
                .any(|(_, paint)| is_night_face(*paint)),
            "a night-lit globe face"
        );
        assert!(!mesh.lamps.is_empty(), "a globe lamp");
        assert!(
            mesh.lamps.iter().any(|&(_, index)| index == LAMP_INDEX),
            "lamp palette index {LAMP_INDEX}"
        );
    }

    #[test]
    fn the_siren_wires_reach_both_ends() {
        let size = [3.32, 3.02, 1.13];
        let with = build_row(Pole::NAME, row(SIREN_WIRES_ROW), &site(size, 760))
            .expect("siren with wires builds");
        let (lo, hi) = mesh_bounds(&with);
        let wire = corners_with(&with, [0x40, 0x40, 0x40]);
        assert!(
            wire.iter().any(|p| p[0] <= lo[0] + 0.02 * size[0]),
            "wire reaches -x end: {wire:?}"
        );
        assert!(
            wire.iter().any(|p| p[0] >= hi[0] - 0.02 * size[0]),
            "wire reaches +x end: {wire:?}"
        );
        let without =
            build_row(Pole::NAME, row(SIREN_ROW), &site(size, 760)).expect("plain siren builds");
        assert!(
            corners_with(&without, [0x40, 0x40, 0x40]).is_empty(),
            "a siren without wires has no wire geometry"
        );
    }

    #[test]
    fn a_transformer_hangs_only_where_asked() {
        let size = [1.42, 4.5, 0.53];
        let with = build_row(
            Pole::NAME,
            row(UTILITY_POLE_TRANSFORMER_ROW),
            &site(size, 680),
        )
        .expect("utility pole with transformer builds");
        assert!(
            !corners_with(&with, [0x8c, 0x90, 0x94]).is_empty(),
            "transformer geometry"
        );
        let without = build_row(Pole::NAME, row(UTILITY_POLE_ROW), &site(size, 680))
            .expect("plain utility pole builds");
        assert!(
            corners_with(&without, [0x8c, 0x90, 0x94]).is_empty(),
            "a utility pole without the feature has no transformer"
        );
    }

    #[test]
    fn the_utility_pole_has_two_crossarms() {
        let size = [1.42, 4.5, 0.53];
        let mesh = build_row(Pole::NAME, row(UTILITY_POLE_ROW), &site(size, 680))
            .expect("utility pole builds");
        let mut heights: Vec<u32> = corners_with(&mesh, [0x7a, 0x48, 0x34])
            .into_iter()
            .filter(|p| p[1] > 0.8 * size[1])
            .map(|p| (p[1] * 1000.0).round().to_bits())
            .collect();
        heights.sort_unstable();
        heights.dedup();
        assert!(
            heights.len() >= 2,
            "two crossarm heights above 0.8 of the box: {heights:?}"
        );
    }

    #[test]
    fn a_tiny_budget_still_builds_within_budget() {
        let size = [1.0, 3.0, 1.0];
        for (label, text) in [
            ("traffic-light", TRAFFIC_LIGHT_ROW),
            ("globe-lamp", GLOBE_LAMP_ROW),
            ("siren", SIREN_ROW),
            ("siren-wires", SIREN_WIRES_ROW),
            ("street-lamp", STREET_LAMP_ROW),
            ("utility-pole", UTILITY_POLE_ROW),
            ("utility-transformer", UTILITY_POLE_TRANSFORMER_ROW),
        ] {
            let mesh = build_row(Pole::NAME, row(text), &site(size, 16))
                .unwrap_or_else(|err| panic!("{label}: {err}"));
            assert!(
                mesh.triangles.len() <= 16,
                "{label}: {} triangles over a tiny budget",
                mesh.triangles.len()
            );
        }
    }
}
