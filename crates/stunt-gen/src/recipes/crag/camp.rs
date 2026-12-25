//! The distant army camp: a hangar, a row of armoured vehicles, square pads, a grid of
//! ridge tents and two truck columns, in olive drab shades. Every item is a prism or a
//! ridge extrusion of a few triangles, painted from its own stream.

use crate::parts::rock::{prism, tones};
use crate::prelude::*;
use crate::solid::facing;

/// The point at plan shares `[p, q]` and height share `h` in box `b`.
fn at(b: Box3, p: f32, q: f32, h: f32) -> [f32; 3] {
    b.point_at([1.0 - p, h, q])
}

/// A rectangular prism over plan shares `p0..p1` by `q0..q1`, from `foot` to `top`.
fn rect(b: Box3, p0: f32, p1: f32, q0: f32, q1: f32, foot: f32, top: f32) -> Solid {
    prism(b, &[[p0, q0], [p1, q0], [p1, q1], [p0, q1]], foot, top)
}

/// One painted item `solid`, toned in olive drab from its own stream `stream`, added when
/// `budget` can pay for it.
fn item(site: &Site, stream: &str, solid: Solid, budget: &mut Budget, m: &mut Model) {
    let mut rng = site.rng(stream);
    let mut child = Model::new();
    let colours = tones(&solid, swatch::OLIVE_DRAB, &mut rng);
    child.add_painted(solid, colours, Look::Flat);
    m.try_add(budget, child);
}

/// A gabled roof over plan shares `p0..p1` by `q0..q1`: walls to `base`, ridge along `p`
/// at `ridge`.
fn hangar_roof(b: Box3, p0: f32, p1: f32, q0: f32, q1: f32, base: f32, ridge: f32) -> Solid {
    let z = |q: f32| at(b, 0.0, q, 0.0)[2];
    let Ok(profile) = Profile::poly(&[
        [base * b.height(), z(q0)],
        [base * b.height(), z(q1)],
        [ridge * b.height(), f32::midpoint(z(q0), z(q1))],
    ]) else {
        return Solid::default();
    };
    let (x1, x0) = (at(b, p1, 0.0, 0.0)[0], at(b, p0, 0.0, 0.0)[0]);
    Solid::extrude(&profile, Axis::X, x1..x0, Caps::Both).unwrap_or_default()
}

/// A ridge tent over plan shares `p0..p1` by `q0..q1`, ridge along `q` at height `top`.
fn tent(b: Box3, p0: f32, p1: f32, q0: f32, q1: f32, top: f32) -> Solid {
    let x = |p: f32| at(b, p, 0.0, 0.0)[0];
    let (x0, x1) = (x(p1), x(p0));
    let Ok(profile) = Profile::poly(&[
        [x0, 0.0],
        [x1, 0.0],
        [f32::midpoint(x0, x1), top * b.height()],
    ]) else {
        return Solid::default();
    };
    let (z0, z1) = (at(b, 0.0, q0, 0.0)[2], at(b, 0.0, q1, 0.0)[2]);
    Solid::extrude(&profile, Axis::Z, z0..z1, Caps::Both).unwrap_or_default()
}

/// The distant army camp, drawn whole within 200 triangles: a hangar with a gabled roof
/// at `p` 0.03..0.28, `q` 0.78..0.94 (walls to 0.30 of the height, ridge at 0.48); three
/// armoured vehicles in a row at `p` 0.33..0.66, `q` 0.81..0.89 (hulls to 0.32, turrets
/// to 0.46); five square pads in a diamond at `p` 0.74..1.0, `q` 0.62..0.98 (flat, at 0.02,
/// in a darker olive); a 2×2 grid of ridge tents at `p` 0.33..0.57, `q` 0.57..0.73
/// (ridges at 0.40); and supply truck hulls in two columns, three at `p` 0.07..0.12,
/// `q` 0.04..0.48 and two at `p` 0.26..0.32, `q` 0.03..0.30 (hulls to 0.34).
pub(super) fn camp(site: &Site, bounds: Box3, budget: &mut Budget, m: &mut Model) {
    item(
        site,
        "camp-hangar-walls",
        rect(bounds, 0.03, 0.28, 0.78, 0.94, 0.0, 0.30),
        budget,
        m,
    );
    item(
        site,
        "camp-hangar-roof",
        hangar_roof(bounds, 0.03, 0.28, 0.78, 0.94, 0.30, 0.48),
        budget,
        m,
    );
    for (i, p0) in [0.33, 0.45, 0.57].iter().enumerate() {
        item(
            site,
            &format!("camp-vehicle-{i}-hull"),
            rect(bounds, *p0, *p0 + 0.09, 0.81, 0.89, 0.0, 0.32),
            budget,
            m,
        );
        item(
            site,
            &format!("camp-vehicle-{i}-turret"),
            rect(bounds, *p0 + 0.02, *p0 + 0.07, 0.83, 0.87, 0.32, 0.46),
            budget,
            m,
        );
    }
    for (p, q) in [
        (0.87, 0.80),
        (0.87, 0.93),
        (0.87, 0.67),
        (0.77, 0.80),
        (0.965, 0.80),
    ] {
        let corners = [
            at(bounds, p - 0.035, q - 0.05, 0.02),
            at(bounds, p + 0.035, q - 0.05, 0.02),
            at(bounds, p + 0.035, q + 0.05, 0.02),
            at(bounds, p - 0.035, q + 0.05, 0.02),
        ];
        let mut child = Model::new();
        child.add(
            facing(&corners, [0.0, 1.0, 0.0]),
            swatch::OLIVE_DRAB.darker(0.18),
            Look::Flat,
        );
        m.try_add(budget, child);
    }
    for (i, (p0, q0)) in [(0.33, 0.57), (0.48, 0.57), (0.33, 0.66), (0.48, 0.66)]
        .iter()
        .enumerate()
    {
        item(
            site,
            &format!("camp-tent-{i}"),
            tent(bounds, *p0, *p0 + 0.09, *q0, *q0 + 0.07, 0.40),
            budget,
            m,
        );
    }
    for (i, q0) in [0.04, 0.20, 0.36].iter().enumerate() {
        item(
            site,
            &format!("camp-truck-{i}"),
            rect(bounds, 0.07, 0.12, *q0, *q0 + 0.12, 0.0, 0.34),
            budget,
            m,
        );
    }
    for (i, q0) in [0.03, 0.18].iter().enumerate() {
        item(
            site,
            &format!("camp-truck-{}", i + 3),
            rect(bounds, 0.26, 0.32, *q0, *q0 + 0.12, 0.0, 0.34),
            budget,
            m,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recipes::crag::Crag;
    use crate::testing::{CheckOpts, check_recipe, recipe_case};

    #[test]
    fn far_camp_fills_its_box_within_its_budget() {
        let cases = [recipe_case(
            "far-camp-0x0464",
            r#"{ kind = "far_camp", stone = "brown" }"#,
        )];
        check_recipe::<Crag>(
            &cases,
            &[(16, 0)],
            CheckOpts {
                fit: Crag::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }
}
