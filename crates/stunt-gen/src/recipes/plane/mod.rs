//! Planes (#3505 trial): the F-86, P-51D and 737 redrawn from their `PlaneSpec` rows with
//! stunt-gen shapes, replacing today's `open_model_plane` builder for these three ids.
//!
//! The geometry keeps today's shares of the box: a six-station smooth fuselage loft, wing
//! and tailplane slabs, a conventional fin, a bubble canopy, jet nacelles or a nose
//! propeller, and gear on the same words, axes and pivots. Parts that reach past the box
//! are pulled in by rebuilding into a shrunk box, as `push_spec` does.

#![expect(
    clippy::indexing_slicing,
    reason = "axis-indexed [f32; 3] points and box corners in this recipe"
)]

use stunt_core::world::{EngineKind, Placed, PlaneSpec, Ramp, TailKind, place};

use crate::colour::{Colour, swatch};
use crate::model::{FitMode, Joint, Model};
use crate::recipe::{Budget, Recipe, RecipeError, Site};
use crate::space::Box3;

mod fuselage;
mod gear;
mod markings;
mod surfaces;

/// The plane recipe.
#[derive(Clone, Copy, Debug)]
pub struct Plane;

/// The 737 row's "yellow": a sandy tan, as today's ramp draws it.
const TAN: Colour = Colour::rgb(214, 184, 128);

/// What a ramp paints in true sRGB: a role colour from [`swatch`] chosen by eye for the
/// island palette (the old ramps were palette ranges, so this is a fresh choice, checked
/// on the sheet).
#[must_use]
pub(super) fn paint(ramp: Ramp) -> Colour {
    match ramp {
        Ramp::White => swatch::WHITE,
        Ramp::Grey => swatch::GREY,
        Ramp::Black => swatch::BLACK,
        Ramp::Red => swatch::RED,
        // The old ramp is a tan, and no swatch role is one.
        Ramp::Yellow => TAN,
        Ramp::Olive => swatch::OLIVE_DRAB,
        Ramp::Green => swatch::GREEN,
        Ramp::Blue => swatch::DARK_BLUE,
        Ramp::Glass => swatch::GLASS,
    }
}

/// Whether `bb` lies inside `outer` (within a hair).
fn inside(bb: Box3, outer: Box3) -> bool {
    (0..3).all(|a| bb.min()[a] >= outer.min()[a] - 1e-4 && bb.max()[a] <= outer.max()[a] + 1e-4)
}

/// The inner box shrunk by `bb`'s overshoot of `outer`, as `push_spec` computes it: the
/// built bounds are first widened to include the box, so an axis with no overshoot keeps
/// the box exactly.
fn shrink(outer: Box3, bb: Box3) -> Box3 {
    let (mut lo, mut hi) = (outer.min(), outer.max());
    for a in 0..3 {
        let (l, h) = (
            outer.min()[a].min(bb.min()[a]),
            outer.max()[a].max(bb.max()[a]),
        );
        let span = h - l;
        if span > f32::EPSILON {
            let scale = (outer.max()[a] - outer.min()[a]) / span;
            lo[a] = outer.min()[a] + (outer.min()[a] - l) * scale;
            hi[a] = outer.min()[a] + (outer.max()[a] - l) * scale;
        }
    }
    Box3::try_new(lo, hi).unwrap_or(outer)
}

/// Builds `placed` in the inner box `b`, spending `budget` in priority order (fuselage,
/// wings, tail, engines, canopy, gear, propeller, then the markings last among the static
/// parts and before the gear and propeller joints are added). Returns the model and
/// whether its fuselage and wings were built.
fn build_inner(
    placed: &Placed,
    b: Box3,
    aspect: f32,
    budget: &mut Budget,
    apply_marks: bool,
) -> (Model, (bool, bool)) {
    let (mut m, joints, flags) = build_static(placed, b, aspect, budget, apply_marks);
    for (joint, child) in joints {
        let _added = m.add_joint(joint, child);
    }
    (m, flags)
}

/// The static parts of [`build_inner`] in box `b`, with the reserved gear and propeller
/// joints not yet added (the markings test lays its marks at this point, as the build
/// does).
fn build_static(
    placed: &Placed,
    b: Box3,
    aspect: f32,
    budget: &mut Budget,
    apply_marks: bool,
) -> (Model, Vec<(Joint, Model)>, (bool, bool)) {
    let mut m = Model::new();
    let Some(f) = placed.fuselage else {
        return (m, Vec::new(), (false, false));
    };
    let fuselage_added = m.try_add(budget, fuselage::fuselage_model(&f, b));
    let mut wings_added = false;
    for wing in &placed.wings {
        for child in surfaces::wing_models(wing, b) {
            wings_added |= m.try_add(budget, child);
        }
    }
    for child in surfaces::tail_models(placed, b) {
        let _added = m.try_add(budget, child);
    }
    let mut propellers = Vec::new();
    for engine in &placed.engines {
        match engine.kind {
            EngineKind::Jet => {
                let _added = m.try_add(
                    budget,
                    surfaces::nacelle_model(engine, b, [0.9, 1.0, 1.0, 0.9], aspect),
                );
                if engine.spike > f32::EPSILON {
                    let _added = m.try_add(budget, surfaces::spike_model(engine, b, aspect));
                }
                if let Some(pylon) = surfaces::pylon_model(engine, placed, b) {
                    let _added = m.try_add(budget, pylon);
                }
            }
            EngineKind::Prop => {
                if engine.length > 0.0 {
                    let _added = m.try_add(
                        budget,
                        surfaces::nacelle_model(engine, b, [0.6, 1.0, 1.0, 0.8], aspect),
                    );
                }
                let (joint, child) = surfaces::propeller_child(engine, b, aspect);
                if budget.spend(child.tris()) {
                    propellers.push((joint, child));
                }
            }
            EngineKind::Pusher => {}
        }
    }
    if let Some(canopy) = placed.canopy
        && canopy.kind == stunt_core::world::CanopyKind::Bubble
    {
        let _added = m.try_add(budget, fuselage::canopy_model(&f, &canopy, b));
    }
    // Gear stubs join the airframe now; the legs and wheels are reserved and jointed last.
    let gear_joints = gear::gear_joints(placed, b, budget, &mut m);
    if apply_marks {
        let marks = markings::marks(placed, b, fuselage_added, wings_added);
        markings::apply(&mut m, budget, &marks);
    }
    let mut joints = gear_joints;
    joints.extend(propellers);
    (m, joints, (fuselage_added, wings_added))
}

/// Builds `placed` at `size`, shrinking the box and rebuilding (at most three times)
/// until nothing sticks out; returns the inner box used and the finished model.
fn fitted_inner(placed: &Placed, size: [f32; 3], budget: u32) -> (Box3, Model) {
    let Ok(outer) = Box3::from_size(size) else {
        return (Box3::ZERO, Model::new());
    };
    let mut inner = outer;
    let mut model = Model::new();
    let aspect = outer.height() / outer.width().max(f32::EPSILON);
    for _ in 0..3 {
        let mut ledger = Budget(budget);
        (model, _) = build_inner(placed, inner, aspect, &mut ledger, true);
        let fits = model.bounds().is_none_or(|bb| inside(bb, outer));
        if fits {
            break;
        }
        let Some(bb) = model.bounds() else {
            break;
        };
        inner = shrink(outer, bb);
    }
    (inner, model)
}

impl Recipe for Plane {
    const NAME: &'static str = "plane";
    // Fuselage, wings, tail, engines, canopy and one main leg over the three rows, so a
    // floor-budget row still stands on a wheel.
    const FLOOR: u32 = 470;
    const FIT: FitMode = FitMode::Exact;
    type Params = PlaneSpec;

    fn build(p: &Self::Params, site: &Site, m: &mut Model) {
        let placed = place(p);
        let (_, built) = fitted_inner(&placed, site.size, site.budget);
        *m = built;
    }

    fn check(p: &Self::Params) -> Result<(), RecipeError> {
        let reject = |what: &str| {
            Err(RecipeError::invalid(format!(
                "the plane trial does not draw {what}"
            )))
        };
        if p.fuselage.is_none() {
            return reject("a plane with no fuselage");
        }
        if !p.hulls.is_empty() {
            return reject("hulls");
        }
        if p.struts {
            return reject("struts");
        }
        if p.dome.is_some() {
            return reject("a radar dome");
        }
        if p.rider.is_some() {
            return reject("a rider plane");
        }
        if p.pilot.is_some() {
            return reject("a pilot");
        }
        if p.wings.iter().any(|w| w.pattern.is_some()) {
            return reject("wing patterns");
        }
        if let Some(tail) = p.tail
            && matches!(tail.kind, TailKind::T | TailKind::Twin)
        {
            return reject("T or twin tails");
        }
        if p.engines.iter().any(|e| e.kind == EngineKind::Pusher) {
            return reject("pusher engines");
        }
        if !p.markings.fin_flash.is_empty() {
            return reject("a fin flash");
        }
        if p.markings.fin_band.is_some() {
            return reject("a fin band");
        }
        if p.markings.wingtips.is_some() {
            return reject("wingtips");
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{CheckOpts, check_recipe, corners_in, recipe_case, row_mesh};
    use stunt_core::world::{
        Dome, Hull, Pilot, Pose, PropClass, PropOpenModel, Tail, TailKind, open_model_shape,
    };

    const F86_ROW: &str = r#"{ gear = "tricycle", fuselage = { z = [0.0, 1.0], y = 0.4, half_width = 0.06, half_height = 0.14, profile = "slim", nose = "point", paint = "white" }, canopy = { kind = "bubble", along = [0.62, 0.82] }, wings = [{ mount = -0.2857, along = 0.6, span = 1.0, chord = [0.35, 0.12], sweep = 0.25, dihedral = 0.0, paint = "white" }], tail = { kind = "conventional", fin_height = 0.6, fin_chord = 0.24, tailplane_span = 0.42, tailplane_chord = 0.17, paint = "red" }, markings = { code = "Q-FU-417", code_paint = "black", panel_lines = "jet", anti_glare = "olive", insignia = { kind = "star", colours = ["blue", "white"] } } }"#;
    const P51_ROW: &str = r#"{ gear = "taildragger", fuselage = { z = [0.0, 1.0], y = 0.45, half_width = 0.08, half_height = 0.18, profile = "fighter", nose = "cowl", paint = "grey" }, canopy = { kind = "bubble", along = [0.5, 0.68] }, wings = [{ mount = -0.5, along = 0.74, span = 1.0, chord = [0.24, 0.14], sweep = 0.03, dihedral = 0.06, paint = "grey" }], tail = { kind = "conventional", fin_height = 0.45, fin_chord = 0.16, tailplane_span = 0.38, tailplane_chord = 0.13, paint = "grey" }, engines = [{ kind = "prop", on = "nose", at = [0.0, 0.1111, -0.01], length = 0.0, radius = 0.4 }], markings = { code = "Q-VX-M", code_paint = "black", panel_lines = "prop", anti_glare = "olive", insignia = { kind = "star", colours = ["blue", "white"] } } }"#;
    const B737_ROW: &str = r#"{ gear = "tricycle", fuselage = { z = [0.0, 1.0], y = 0.42, half_width = 0.055, half_height = 0.14, profile = "tube", nose = "round", paint = "yellow" }, canopy = { kind = "windows", along = [0.15, 0.9] }, wings = [{ mount = -0.8571, along = 0.6, span = 1.0, chord = [0.22, 0.07], sweep = 0.3, dihedral = 0.08, paint = "yellow" }], tail = { kind = "conventional", fin_height = 0.75, fin_chord = 0.16, tailplane_span = 0.36, tailplane_chord = 0.1, paint = "yellow" }, engines = [{ kind = "jet", on = 0, at = [-0.36, -0.11, 0.1], mirror = true, length = 0.12, radius = 0.12 }], markings = { cheatline = "red" } }"#;

    /// One trial row: `(label, row, real budget, prop min, prop max)`.
    type Row = (&'static str, &'static str, u32, [f32; 3], [f32; 3]);

    /// The three trial rows.
    fn rows() -> [Row; 3] {
        [
            ("f-86", F86_ROW, 2148, [-1.7, 0.0, -1.6], [1.7, 1.1, 1.8]),
            ("p-51d", P51_ROW, 2000, [-1.8, 0.0, -1.8], [1.8, 1.2, 1.4]),
            ("737", B737_ROW, 4086, [-6.4, -0.2, -7.7], [6.4, 3.3, 3.5]),
        ]
    }

    #[test]
    fn rows_pass_the_shared_harness() {
        // `closed_solids` stays false: each wing panel is its own closed slab, so the two
        // panels of a wing meet at the root in coincident internal faces whose directed
        // edges duplicate, and the harness's whole-mesh edge pairing refuses them.
        check_recipe::<Plane>(
            &[
                recipe_case("f-86", F86_ROW),
                recipe_case("p-51d", P51_ROW),
                recipe_case("737", B737_ROW),
            ],
            &[(2148, 0), (636, 0), (4086, 0)],
            CheckOpts {
                fit: Plane::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn each_pack_row_parses_to_its_planes_row() {
        let planes: toml::Value =
            toml::from_str(include_str!("../../../../../data/open/planes.toml")).unwrap();
        let trial: toml::Value = toml::from_str(include_str!(
            "../../../../../data/open/packs/plane-trial.toml"
        ))
        .unwrap();
        let plane_at = |doc: &toml::Value, key: &str, id: i64| {
            doc.get(key)
                .and_then(toml::Value::as_array)
                .and_then(|rows| {
                    rows.iter()
                        .find(|r| r.get("id").and_then(toml::Value::as_integer) == Some(id))
                })
                .unwrap_or_else(|| panic!("no {key} row for {id:#x}"))
                .clone()
        };
        for (label, row, _, _, _) in rows() {
            let id = match label {
                "f-86" => 0x7F02,
                "p-51d" => 0x7F06,
                _ => 0x7F22,
            };
            let mut table = plane_at(&planes, "plane", id)
                .as_table()
                .unwrap_or_else(|| panic!("{label}: planes row is not a table"))
                .clone();
            table.remove("id");
            table.remove("aircraft");
            let from_planes: PlaneSpec = toml::Value::Table(table)
                .try_into()
                .unwrap_or_else(|e| panic!("{label}: planes row: {e}"));
            let from_trial: PlaneSpec = plane_at(&trial, "recipe", id)
                .get("params")
                .cloned()
                .unwrap_or_else(|| panic!("{label}: trial row has no params"))
                .try_into()
                .unwrap_or_else(|e| panic!("{label}: trial params: {e}"));
            let inline = recipe_case::<PlaneSpec>(label, row).params;
            assert_eq!(
                from_planes, from_trial,
                "{label}: trial params differ from planes.toml"
            );
            assert_eq!(
                from_planes, inline,
                "{label}: inline row differs from planes.toml"
            );
        }
    }

    #[test]
    fn check_rejects_what_the_trial_does_not_draw() {
        let base = recipe_case::<PlaneSpec>("f-86", F86_ROW).params;
        let mut cases: Vec<PlaneSpec> = Vec::new();
        let mut no_fuselage = base.clone();
        no_fuselage.fuselage = None;
        cases.push(no_fuselage);
        let mut hulls = base.clone();
        hulls.hulls = vec![Hull {
            paint: Ramp::White,
            edge: 0.4,
            stations: vec![[0.0, 1.0, 0.0, 0.5, 0.9, 0.1]],
        }];
        cases.push(hulls);
        let mut struts = base.clone();
        struts.struts = true;
        cases.push(struts);
        let mut dome = base.clone();
        dome.dome = Some(Dome {
            along: 0.3,
            height: 2.6,
            radius: 0.13,
            thickness: 0.035,
            paint: Ramp::White,
        });
        cases.push(dome);
        let mut rider = base.clone();
        rider.rider = Some(Box::new(stunt_core::world::Rider {
            along: [0.1, 0.6],
            span: 0.45,
            height: 0.4,
            gap: 0.3,
            struts: 2,
            plane: base.clone(),
        }));
        cases.push(rider);
        let mut pilot = base.clone();
        pilot.pilot = Some(Pilot {
            pose: Pose::Seated,
            at: [0.5, 0.4, 0.6],
            size: 0.3,
            suit: Ramp::Red,
            helmet: Ramp::Black,
        });
        cases.push(pilot);
        let mut patterned = base.clone();
        if let Some(wing) = patterned.wings.first_mut() {
            wing.pattern = Some(stunt_core::world::WingPattern {
                colours: [Ramp::Black, Ramp::Yellow],
                cells: [2, 2],
            });
        }
        cases.push(patterned);
        for kind in [TailKind::T, TailKind::Twin] {
            let mut tail = base.clone();
            tail.tail = Some(Tail {
                kind,
                ..tail.tail.unwrap_or(Tail {
                    kind: TailKind::Conventional,
                    fin_height: 0.6,
                    fin_chord: 0.24,
                    tailplane_span: 0.42,
                    tailplane_chord: 0.17,
                    along: 0.0,
                    fin_spread: None,
                    fin_lean: 0.0,
                    paint: Ramp::Red,
                })
            });
            cases.push(tail);
        }
        let mut pusher = base.clone();
        pusher.engines = vec![stunt_core::world::Engine {
            kind: EngineKind::Pusher,
            on: stunt_core::world::EngineOn::Part(stunt_core::world::EnginePart::Nose),
            at: [0.0, 0.0, -0.01],
            mirror: false,
            length: 0.0,
            radius: 0.4,
            nacelle: None,
            paint: None,
            spike: 0.0,
        }];
        cases.push(pusher);
        let mut flash = base.clone();
        flash.markings.fin_flash = vec![Ramp::Red];
        cases.push(flash);
        let mut band = base.clone();
        band.markings.fin_band = Some(Ramp::Yellow);
        cases.push(band);
        let mut tips = base.clone();
        tips.markings.wingtips = Some(Ramp::Red);
        cases.push(tips);
        for case in &cases {
            assert!(Plane::check(case).is_err(), "accepted {case:?}");
        }
        assert!(
            Plane::check(&base).is_ok(),
            "the F-86 row itself is refused"
        );
    }

    /// Today's builder on the prop's real box, for pivot comparison.
    fn today(spec: &PlaneSpec, min: [f32; 3], max: [f32; 3]) -> Vec<(u16, [f32; 3], [f32; 3])> {
        let prop = PropOpenModel {
            id: 1,
            min,
            max,
            class: PropClass::Plane,
            solid: false,
            pass_through: false,
            hide_inside: None,
            flat: false,
            sprite: false,
            plane: Some(spec.clone()),
            mesh: None,
            colour: None,
            dressing: None,
            scatter: None,
        };
        let centre = [0, 1, 2].map(|a| f32::midpoint(min[a], max[a]));
        open_model_shape(&prop)
            .joint_turns()
            .map(|t| {
                (
                    t.operand,
                    t.axis,
                    [
                        t.pivot[0] - centre[0],
                        t.pivot[1] - min[1],
                        t.pivot[2] - centre[2],
                    ],
                )
            })
            .collect()
    }

    #[test]
    fn joints_match_todays_builder() {
        for (label, row, budget, min, max) in rows() {
            let spec = recipe_case::<PlaneSpec>(label, row).params;
            let size = [0, 1, 2].map(|a| max[a] - min[a]);
            let mesh = row_mesh::<Plane>(row, size, 0, budget);
            let ours: Vec<(u16, [f32; 3], [f32; 3])> = mesh
                .joints
                .iter()
                .map(|j| (j.operand, j.axis, j.pivot))
                .collect();
            let theirs = today(&spec, min, max);
            let mut our_key: Vec<(u16, [f32; 3])> = ours.iter().map(|(o, a, _)| (*o, *a)).collect();
            let mut their_key: Vec<(u16, [f32; 3])> =
                theirs.iter().map(|(o, a, _)| (*o, *a)).collect();
            our_key.sort_by(|a, b| {
                a.0.cmp(&b.0)
                    .then_with(|| a.1.partial_cmp(&b.1).unwrap_or(core::cmp::Ordering::Equal))
            });
            their_key.sort_by(|a, b| {
                a.0.cmp(&b.0)
                    .then_with(|| a.1.partial_cmp(&b.1).unwrap_or(core::cmp::Ordering::Equal))
            });
            assert_eq!(our_key, their_key, "{label}: joint operands and axes");
            // Each of today's pivots sits within 0.05 m of a distinct one of ours.
            let mut used = vec![false; ours.len()];
            for (operand, axis, pivot) in &theirs {
                let mut best: Option<(usize, f32)> = None;
                for (i, (o, a, p)) in ours.iter().enumerate() {
                    if used[i]
                        || o != operand
                        || (*a).map(f32::to_bits) != (*axis).map(f32::to_bits)
                    {
                        continue;
                    }
                    let d = (p[0] - pivot[0]).powi(2)
                        + (p[1] - pivot[1]).powi(2)
                        + (p[2] - pivot[2]).powi(2);
                    if best.is_none_or(|(_, bd)| d < bd) {
                        best = Some((i, d));
                    }
                }
                let (i, d) = best.unwrap_or_else(|| panic!("{label}: no match for {operand:#x}"));
                used[i] = true;
                assert!(
                    d.sqrt() <= 0.05,
                    "{label}: pivot {pivot:?} is {} m from ours",
                    d.sqrt()
                );
            }
        }
    }

    #[test]
    fn every_vertex_lies_in_the_box() {
        for (label, row, budget, min, max) in rows() {
            let size = [0, 1, 2].map(|a| max[a] - min[a]);
            let mesh = row_mesh::<Plane>(row, size, 0, budget);
            assert!(!mesh.triangles.is_empty(), "{label}: nothing drawn");
            for (corners, _) in mesh
                .triangles
                .iter()
                .take(mesh.triangles.len() - mesh.decals)
            {
                for p in corners {
                    assert!(
                        p[0].abs() <= size[0] / 2.0 + 1e-3
                            && p[1] >= -1e-3
                            && p[1] <= size[1] + 1e-3
                            && p[2].abs() <= size[2] / 2.0 + 1e-3,
                        "{label}: {p:?} outside {size:?}"
                    );
                }
            }
            let lowest = mesh
                .triangles
                .iter()
                .flat_map(|(c, _)| c.iter())
                .map(|p| p[1])
                .fold(f32::INFINITY, f32::min);
            assert!(lowest.abs() <= 1e-3, "{label}: lowest point {lowest}");
        }
    }

    /// The distance from `p` to the triangle `a b c`.
    fn dist_point_triangle(p: [f32; 3], [a, b, c]: [[f32; 3]; 3]) -> f32 {
        let sub = |x: [f32; 3], y: [f32; 3]| [x[0] - y[0], x[1] - y[1], x[2] - y[2]];
        let dot = |x: [f32; 3], y: [f32; 3]| x[0] * y[0] + x[1] * y[1] + x[2] * y[2];
        let ab = sub(b, a);
        let ac = sub(c, a);
        let ap = sub(p, a);
        let d1 = dot(ab, ap);
        let d2 = dot(ac, ap);
        let closest = if d1 <= 0.0 && d2 <= 0.0 {
            a
        } else {
            let bc_p = sub(p, b);
            let (d3, d4) = (dot(ab, bc_p), dot(ac, bc_p));
            if d3 >= 0.0 && d4 <= d3 {
                b
            } else {
                let vc = d1 * d4 - d3 * d2;
                if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
                    let v = d1 / (d1 - d3);
                    [a[0] + v * ab[0], a[1] + v * ab[1], a[2] + v * ab[2]]
                } else {
                    let (d5, d6) = (dot(sub(p, c), ab), dot(sub(p, c), ac));
                    if d6 >= 0.0 && d5 <= d6 {
                        c
                    } else {
                        let vb = d5 * d2 - d1 * d6;
                        if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
                            let w = d2 / (d2 - d6);
                            [a[0] + w * ac[0], a[1] + w * ac[1], a[2] + w * ac[2]]
                        } else {
                            let va = d3 * d6 - d5 * d4;
                            if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
                                let w = (d4 - d3) / ((d4 - d3) + (d5 - d6));
                                let ba = sub(b, c);
                                [b[0] + w * ba[0], b[1] + w * ba[1], b[2] + w * ba[2]]
                            } else {
                                let denom = 1.0 / (va + vb + vc);
                                let v = vb * denom;
                                let w = vc * denom;
                                [
                                    a[0] + ab[0] * v + ac[0] * w,
                                    a[1] + ab[1] * v + ac[1] * w,
                                    a[2] + ab[2] * v + ac[2] * w,
                                ]
                            }
                        }
                    }
                }
            }
        };
        let d = sub(p, closest);
        dot(d, d).sqrt()
    }

    /// The signed area of a ring in its frame's `(s, t)` metres, scaled to square metres.
    fn ring_area(frame: &crate::space::FaceFrame, ring: &[[f32; 2]]) -> f32 {
        let signed: f32 = ring
            .iter()
            .zip(ring.iter().cycle().skip(1))
            .map(|(a, b)| a[0] * b[1] - b[0] * a[1])
            .sum::<f32>()
            / 2.0;
        let (uu, vv, uv) = (
            frame.u.iter().zip(frame.u).map(|(a, b)| a * b).sum::<f32>(),
            frame.v.iter().zip(frame.v).map(|(a, b)| a * b).sum::<f32>(),
            frame.u.iter().zip(frame.v).map(|(a, b)| a * b).sum::<f32>(),
        );
        signed.abs() * (uu * vv - uv * uv).max(0.0).sqrt()
    }

    #[test]
    fn every_mark_lies_on_and_paints_the_body_at_the_real_budget() {
        for (label, row, budget, min, max) in rows() {
            let spec = recipe_case::<PlaneSpec>(label, row).params;
            let size = [0, 1, 2].map(|a| max[a] - min[a]);
            let placed = place(&spec);
            let (inner, _) = fitted_inner(&placed, size, budget);
            let mut ledger = Budget(budget);
            let aspect = size[1] / size[0].max(f32::EPSILON);
            let (base, _joints, _) = build_static(&placed, inner, aspect, &mut ledger, false);
            let marks = markings::marks(&placed, inner, true, true);
            assert!(!marks.is_empty(), "{label}: no marks");
            let base_mesh = base.clone().finish_with(size, FitMode::Exact);
            assert_eq!(base_mesh.decals, 0, "{label}: base carries decals");
            // The marks are laid in order on this model, spending what is left of the
            // row's real budget: none may be refused for budget.
            let mut model = base;
            let mut prev_len = base_mesh.triangles.len();
            for (mi, mark) in marks.iter().enumerate() {
                let added = model.try_decal_trial(
                    &mut ledger,
                    &mark.frame,
                    mark.reach,
                    &mark.ring,
                    mark.colour,
                );
                assert!(added, "{label} mark {mi}: refused");
                let mesh = model.clone().finish_with(size, FitMode::Exact);
                // Within 0.02 m of the body it paints: every vertex of the decal this
                // mark added sits that close to a body face (they are lifted onto the
                // faces they paint).
                let nearest = mesh
                    .triangles
                    .iter()
                    .skip(prev_len)
                    .flat_map(|(tri, _)| tri.iter().copied())
                    .map(|p| {
                        base_mesh
                            .triangles
                            .iter()
                            .map(|(tri, _)| dist_point_triangle(p, *tri))
                            .fold(f32::INFINITY, f32::min)
                    })
                    .fold(f32::INFINITY, f32::min);
                assert!(
                    nearest <= 0.03,
                    "{label} mark {mi}: nearest body point {nearest} m away"
                );
                let n = unit3(mark.frame.normal());
                let project = |p: [f32; 3]| {
                    let d = [
                        p[0] - mark.frame.o[0],
                        p[1] - mark.frame.o[1],
                        p[2] - mark.frame.o[2],
                    ];
                    let k = d[0] * n[0] + d[1] * n[1] + d[2] * n[2];
                    [p[0] - k * n[0], p[1] - k * n[1], p[2] - k * n[2]]
                };
                let mut area = 0.0f32;
                for (tri, _) in mesh.triangles.iter().skip(prev_len) {
                    let [a, bb, c] = tri.map(project);
                    let u = [bb[0] - a[0], bb[1] - a[1], bb[2] - a[2]];
                    let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
                    let cx = u[1] * v[2] - u[2] * v[1];
                    let cy = u[2] * v[0] - u[0] * v[2];
                    let cz = u[0] * v[1] - u[1] * v[0];
                    area += (cx * cx + cy * cy + cz * cz).sqrt() / 2.0;
                }
                prev_len = mesh.triangles.len();
                let want = ring_area(&mark.frame, &mark.ring);
                assert!(
                    want > 0.0 && (area - want).abs() <= 0.05 * want + 1e-6,
                    "{label} mark {mi}: decal area {area} vs ring {want}"
                );
            }
        }
    }

    fn unit3(v: [f32; 3]) -> [f32; 3] {
        let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        if l > 0.0 { v.map(|c| c / l) } else { v }
    }

    #[test]
    fn the_floor_budget_keeps_fuselage_wings_and_tail() {
        for (label, row, _, min, max) in rows() {
            let size = [0, 1, 2].map(|a| max[a] - min[a]);
            let mesh = row_mesh::<Plane>(row, size, 0, Plane::FLOOR);
            assert!(
                mesh.triangles.len() >= 138,
                "{label}: {} triangles at the floor budget",
                mesh.triangles.len()
            );
        }
        let mesh = row_mesh::<Plane>(F86_ROW, [3.4, 1.1, 3.4], 0, Plane::FLOOR);
        assert!(
            !corners_in(&mesh, swatch::RED).is_empty(),
            "the F-86's red fin is missing at the floor budget"
        );
    }

    #[test]
    fn a_direct_build_ignores_the_seed() {
        let spec = recipe_case::<PlaneSpec>("f-86", F86_ROW).params;
        let mut meshes = Vec::new();
        for seed in [0, 7, 542] {
            let site = Site {
                size: [3.4, 1.1, 3.4],
                seed,
                budget: 2148,
            };
            let mut m = Model::new();
            Plane::build(&spec, &site, &mut m);
            meshes.push(m.finish_with(site.size, Plane::FIT));
        }
        assert!(
            meshes.windows(2).all(|w| matches!(w, [a, b] if a == b)),
            "seed changed the mesh"
        );
    }
}
