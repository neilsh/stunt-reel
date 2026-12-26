//! Planes: each [`PlaneSpec`] row drawn with stunt-gen shapes from the places and sizes it
//! gives, its propellers and gear turning on their angle-bank words.
//!
//! A row's parts are: smooth fuselage loft, wing and
//! tailplane slabs, fins (conventional, T and twin), hulls, struts, a bubble canopy or
//! radar dome, jet nacelles and nose or pusher propellers, gear, pilot and rider, and
//! the painted markings. The build fits by measurement: without marks it measures its
//! own bounds and remaps the inner box so they land on the prop's box, then builds once
//! more with the marks.

#![expect(
    clippy::indexing_slicing,
    reason = "axis-indexed [f32; 3] points and box corners in this recipe"
)]

use stunt_core::contracts::GroundKind;

use crate::colour::{Colour, swatch};
use crate::model::{FitMode, Joint, Model};
use crate::recipe::{Budget, Recipe, RecipeError, Site};
use crate::space::Box3;

mod crew;
mod fuselage;
mod gear;
mod glyphs;
mod hull;
mod markings;
mod outline;
mod resolve;
mod spec;
mod surfaces;

use glyphs::{stroke_quads, text_width};
use outline::{
    PROP_LEGS, PROP_WHEELS, Panel, RING_SIDES, Ring, WHEEL_RADIUS, fuselage_rings, wing_panels,
};
use resolve::{
    Placed, PlacedCanopy, PlacedDome, PlacedEngine, PlacedRider, PlacedTail, PlacedWing, place,
};
pub use spec::{
    Canopy, CanopyKind, Code, CodeError, Dome, Engine, EngineKind, EngineOn, EnginePart, Fuselage,
    Gear, Hull, Insignia, InsigniaKind, InsigniaOn, Markings, Nose, PanelLines, Pilot, PlaneSpec,
    Pose, Profile, Ramp, Rider, Tail, TailKind, Wing, WingPattern,
};

/// The plane recipe.
#[derive(Clone, Copy, Debug)]
pub struct Plane;

/// The 737 row's "yellow": a sandy tan.
const TAN: Colour = Colour::rgb(214, 184, 128);

/// What a ramp paints in true sRGB: a role colour from [`swatch`] chosen by eye for the
/// island palette (checked on the sheet).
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

/// Whether the built bounds `bb` land on `outer` within 0.1 mm on every side of every
/// axis whose measured span is not zero.
fn converged(bb: Box3, outer: Box3) -> bool {
    (0..3).all(|a| {
        let span = bb.max()[a] - bb.min()[a];
        span <= f32::EPSILON
            || ((bb.min()[a] - outer.min()[a]).abs() <= 1e-4
                && (bb.max()[a] - outer.max()[a]).abs() <= 1e-4)
    })
}

/// The inner box remapped so the measured bounds `bb` land on `outer`, per axis
/// `k = outer span / measured span` (growing as well as shrinking); a zero measured span
/// keeps the inner box on that axis.
fn remap(outer: Box3, inner: Box3, bb: Box3) -> Box3 {
    let (mut lo, mut hi) = (inner.min(), inner.max());
    for a in 0..3 {
        let span = bb.max()[a] - bb.min()[a];
        if span > f32::EPSILON {
            let k = (outer.max()[a] - outer.min()[a]) / span;
            lo[a] = outer.min()[a] + (inner.min()[a] - bb.min()[a]) * k;
            hi[a] = outer.min()[a] + (inner.max()[a] - bb.min()[a]) * k;
        }
    }
    Box3::try_new(lo, hi).unwrap_or(outer)
}

/// Builds `placed` in the inner box `b`, spending `budget` in priority order (fuselage,
/// wings, hulls, struts, tail, engines and propellers, gear, pilot, rider, then the
/// markings, then the fuselage-top attachments, all before the gear and propeller joints are
/// added).
/// Returns the model and whether its fuselage and wings were built.
fn build_inner(
    placed: &Placed,
    b: Box3,
    aspect: f32,
    body: [f32; 3],
    budget: &mut Budget,
    apply_marks: bool,
) -> (Model, (bool, bool)) {
    let (mut m, joints, flags) = build_static(placed, b, aspect, body, budget, apply_marks);
    for (joint, child) in joints {
        let _added = m.add_joint(joint, child);
    }
    // Blue paint is not water: every blue face, marks included, is plain ground.
    m.ground(GroundKind::Plain, blue_shade);
    (m, flags)
}

/// The static parts of [`build_inner`] in box `b`, with the reserved gear and propeller
/// joints not yet added (the markings test lays its marks at this point, as the build
/// does). Parts that hang on a fuselage are skipped where there is none.
fn build_static(
    placed: &Placed,
    b: Box3,
    aspect: f32,
    body: [f32; 3],
    budget: &mut Budget,
    apply_marks: bool,
) -> (Model, Vec<(Joint, Model)>, (bool, bool)) {
    let mut m = Model::new();
    let mut fuselage_added = false;
    if let Some(f) = placed.fuselage {
        fuselage_added = m.try_add(budget, fuselage::fuselage_model(&f, b));
    }
    let mut wings_added = true;
    for wing in &placed.wings {
        for child in surfaces::wing_models(wing, b) {
            wings_added &= m.try_add(budget, child);
        }
    }
    if placed.wings.is_empty() {
        wings_added = false;
    }
    for h in &placed.hulls {
        let _added = m.try_add(budget, hull::hull_model(h, b));
    }
    if placed.struts {
        let _added = m.try_add(budget, surfaces::struts_model(placed, b));
    }
    let fin_count = match (placed.fuselage, placed.tail) {
        (Some(f), Some(tail)) => surfaces::fin_quads(&f, &tail, &placed.wings).len(),
        _ => 0,
    };
    let mut fin_added = false;
    for (i, child) in surfaces::tail_models(placed, b).into_iter().enumerate() {
        let added = m.try_add(budget, child);
        fin_added |= added && i < fin_count;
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
                let (joint, child) =
                    surfaces::propeller_child(engine, b, aspect, engine.at[2], 1.0);
                if budget.spend(child.tris()) {
                    propellers.push((joint, child));
                }
            }
            EngineKind::Pusher => {
                if engine.length > 0.0 {
                    let _added = m.try_add(
                        budget,
                        surfaces::nacelle_model(engine, b, [0.6, 1.0, 1.0, 0.8], aspect),
                    );
                }
                let (joint, child) = surfaces::propeller_child(
                    engine,
                    b,
                    aspect,
                    engine.at[2] - engine.length,
                    -1.0,
                );
                if budget.spend(child.tris()) {
                    propellers.push((joint, child));
                }
            }
        }
    }
    // Gear stubs join the airframe now; the legs and wheels are reserved and jointed last.
    let gear_joints = gear::gear_joints(placed, b, budget, &mut m);
    if let Some(pilot) = &placed.pilot {
        let _added = m.try_add(budget, crew::pilot_model(pilot, &placed.wings, b, body));
    }
    if let Some(rider) = &placed.rider {
        // The rider's parts already spend from `budget` as they are built.
        m.push(crew::rider_model(rider, b, budget));
    }
    if apply_marks {
        let marks = markings::marks(placed, b, fuselage_added, wings_added);
        markings::apply(&mut m, budget, &marks);
        if fuselage_added && fin_added {
            let mut fin_marks = Vec::new();
            markings::fin_marks(placed, b, &mut fin_marks);
            markings::apply(&mut m, budget, &fin_marks);
        }
    }
    // The fuselage-top attachments join after the marks, so no face of theirs lies
    // within a mark's reach and paint meant for the fuselage under them stays covered.
    if let Some(f) = placed.fuselage {
        if let Some(cabin) = surfaces::cabin_model(placed, &f, b) {
            let _added = m.try_add(budget, cabin);
        }
        if let Some(canopy) = placed.canopy
            && canopy.kind == CanopyKind::Bubble
        {
            let _added = m.try_add(budget, fuselage::canopy_model(&f, &canopy, b));
        }
        if let Some(dome) = placed.dome {
            let _added = m.try_add(budget, fuselage::dome_model(&f, &dome, b));
        }
    }
    let mut joints = gear_joints;
    joints.extend(propellers);
    (m, joints, (fuselage_added, wings_added))
}

/// Whether `rgb` is a shade of the recipe's blue paint ([`swatch::DARK_BLUE`]), as
/// [`surfaces::shade_step`] quantises it, or the paint itself.
fn blue_shade(rgb: [u8; 3]) -> bool {
    (0..=8u8).any(|step| surfaces::shade_step(swatch::DARK_BLUE, step).0 == rgb)
}

/// Builds `placed` at `size`, fitting by measurement: build without marks, map the inner
/// box so the measured bounds land on the outer box, and repeat (at most four times)
/// until every side is within 0.1 mm, then build once more with the marks. Returns the
/// inner box used and the finished model.
fn fitted_inner(placed: &Placed, size: [f32; 3], budget: u32) -> (Box3, Model) {
    let Ok(outer) = Box3::from_size(size) else {
        return (Box3::ZERO, Model::new());
    };
    let mut inner = outer;
    let aspect = outer.height() / outer.width().max(f32::EPSILON);
    // The pilot's proportions come from the full box, in every pass.
    let body = crew::body_scale(placed.pilot, outer);
    for _ in 0..4 {
        let mut ledger = Budget(budget);
        let (model, _) = build_inner(placed, inner, aspect, body, &mut ledger, false);
        let Some(bb) = model.bounds() else {
            break;
        };
        if converged(bb, outer) {
            break;
        }
        inner = remap(outer, inner, bb);
    }
    let mut ledger = Budget(budget);
    let (model, _) = build_inner(placed, inner, aspect, body, &mut ledger, true);
    (inner, model)
}

/// Whether every size and place in `p` (and its rider plane's) is finite.
fn spec_is_finite(p: &PlaneSpec) -> bool {
    fn all(xs: &[f32]) -> bool {
        xs.iter().all(|v| v.is_finite())
    }
    let fuselage = p
        .fuselage
        .as_ref()
        .is_none_or(|f| all(&f.z) && all(&[f.y, f.half_width, f.half_height]));
    let canopy = p.canopy.as_ref().is_none_or(|c| all(&c.along));
    let dome = p
        .dome
        .as_ref()
        .is_none_or(|d| all(&[d.along, d.height, d.radius, d.thickness]));
    let wings = p.wings.iter().all(|w| {
        all(&[w.mount, w.gap, w.along, w.span, w.sweep, w.dihedral])
            && all(&w.chord)
            && w.gull.is_none_or(|g| all(&g))
    });
    let hulls = p
        .hulls
        .iter()
        .all(|h| h.edge.is_finite() && h.stations.iter().all(|s| all(s)));
    let tail = p.tail.as_ref().is_none_or(|t| {
        all(&[
            t.fin_height,
            t.fin_chord,
            t.tailplane_span,
            t.tailplane_chord,
            t.along,
            t.fin_lean,
        ]) && t.fin_spread.is_none_or(f32::is_finite)
    });
    let engines = p.engines.iter().all(|e| {
        all(&e.at) && all(&[e.length, e.radius, e.spike]) && e.nacelle.is_none_or(f32::is_finite)
    });
    let pilot = p
        .pilot
        .as_ref()
        .is_none_or(|p| all(&p.at) && p.size.is_finite());
    let rider = p.rider.as_ref().is_none_or(|r| {
        all(&r.along)
            && all(&[r.span, r.height, r.gap])
            && r.plane.wings.len() <= 8
            && r.plane.engines.len() <= 8
            && spec_is_finite(&r.plane)
    });
    let insignia = p
        .markings
        .insignia
        .as_ref()
        .is_none_or(|i| all(&[i.along, i.span]));
    fuselage && canopy && dome && wings && hulls && tail && engines && pilot && rider && insignia
}

impl Recipe for Plane {
    const NAME: &'static str = "plane";
    // Room for the fuselage, wings, tail, engines and one main leg, so a floor-budget row
    // still stands on a wheel.
    const FLOOR: u32 = 470;
    const FIT: FitMode = FitMode::Exact;
    type Params = PlaneSpec;

    fn build(p: &Self::Params, site: &Site, m: &mut Model) {
        let placed = place(p);
        let (_, built) = fitted_inner(&placed, site.size, site.budget);
        *m = built;
    }

    fn check(p: &Self::Params) -> Result<(), RecipeError> {
        if p.wings.len() > 8 || p.engines.len() > 8 {
            return Err(RecipeError::invalid("more than 8 wings or 8 engines"));
        }
        if !spec_is_finite(p) {
            return Err(RecipeError::invalid("a non-finite size or place"));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
