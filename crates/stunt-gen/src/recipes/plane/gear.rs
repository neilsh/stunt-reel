//! Landing gear: legs and wheels placed as today's `push_main_gear`/`push_nose_gear` (the
//! leg top on the lowest wing covering it, else a stub to the fuselage), each leg and wheel
//! a jointed child on its gear word. The stub stays with the airframe.

use stunt_core::world::{
    Fuselage, GEAR_MIRROR_OPERAND, GEAR_OPERAND, Gear, PROP_LEGS, PROP_WHEELS, Placed, Ramp,
    WHEEL_RADIUS, wing_panels,
};

use crate::model::{Look, Model};
use crate::parts::wheel::{Wheel, wheel};
use crate::prelude::*;
use crate::space::Side;

use super::fuselage::rings;
use super::paint;
use super::surfaces::{box_model, panel_lower_at, wings_lowest_first};

/// A fuselage's tapered half-width and half-height at unit `z` (from [`rings`]).
fn fuselage_half_at(f: &Fuselage, z: f32) -> (f32, f32) {
    let rings = rings(f);
    let Some(first) = rings.first() else {
        return (f.half_width, f.half_height);
    };
    if z <= first[0] {
        return (first[2], first[3]);
    }
    for pair in rings.windows(2) {
        let [back, front] = pair else { continue };
        if z <= front[0] {
            let span = front[0] - back[0];
            let t = if span.abs() <= f32::EPSILON {
                0.0
            } else {
                (z - back[0]) / span
            };
            return (
                back[2] + (front[2] - back[2]) * t,
                back[3] + (front[3] - back[3]) * t,
            );
        }
    }
    rings
        .last()
        .map_or((f.half_width, f.half_height), |last| (last[2], last[3]))
}

/// One main wheel with its leg, as a jointed child.
#[expect(
    clippy::too_many_arguments,
    reason = "the placed spec, box, ledger, airframe, leg and wheel all place one leg"
)]
fn main_leg(
    placed: &Placed,
    b: Box3,
    budget: &mut Budget,
    m: &mut Model,
    z: f32,
    axis: [f32; 3],
    leg: ([f32; 3], [f32; 3]),
    wheel_c: [f32; 3],
    operand: u16,
) -> Option<(Joint, Model)> {
    let ([lox, loy, _], [hix, _, _]) = leg;
    let mid_x = lox.midpoint(hix);
    // The lowest wing covering the leg, its `z` clamped into the chord by at most 0.01.
    let mut wing_top: Option<(f32, f32)> = None;
    for wing in wings_lowest_first(&placed.wings) {
        for (_, _, panel) in wing_panels(wing) {
            if let Some((lower, clamped)) = panel_lower_at(&panel, mid_x, z, 0.01)
                && lower > WHEEL_RADIUS
                && placed.fuselage.is_none_or(|f| lower <= f.y)
            {
                wing_top = Some((lower + 0.005, clamped));
                break;
            }
        }
        if wing_top.is_some() {
            break;
        }
    }
    // Else the leg stops level with the belly, on a fixed stub out from the fuselage.
    let (top_y, leg_z) = wing_top.unwrap_or_else(|| {
        placed.fuselage.map_or((leg.1[1], z), |f| {
            let (half_w, half_h) = fuselage_half_at(&f, z);
            let y = f.y - 0.5 * half_h;
            let inner = 0.5 + (mid_x - 0.5).signum() * 0.5 * half_w;
            let stub = box_model(
                b,
                [inner.min(mid_x), y - 0.01, z - 0.005],
                [inner.max(mid_x), y + 0.01, z + 0.005],
                paint(Ramp::Black),
                Look::Flat,
            );
            let _added = m.try_add(budget, stub);
            (y, z)
        })
    });
    let radius = WHEEL_RADIUS * b.height();
    let w = Wheel {
        radius,
        width: radius * 0.6,
        sides: 12,
        hub: 0.45,
    };
    let outer = if mid_x < 0.5 { Side::W } else { Side::E };
    let mut child = box_model(
        b,
        [lox, loy, leg_z - 0.005],
        [hix, top_y, leg_z + 0.005],
        paint(Ramp::Black),
        Look::Flat,
    );
    child.push(wheel(
        b.point_at([wheel_c[0], WHEEL_RADIUS, leg_z]),
        w,
        outer,
        swatch::TYRE,
        swatch::GREY,
    ));
    if !budget.spend(child.tris()) {
        return None;
    }
    Some((
        Joint {
            pivot: b.point_at([mid_x, top_y, leg_z]),
            axis,
            operand,
        },
        child,
    ))
}

/// Adds the gear stubs to `m` and returns the reserved leg joints, in budget order: stubs
/// first (they stay), then each leg and wheel.
#[must_use]
pub(super) fn gear_joints(
    placed: &Placed,
    b: Box3,
    budget: &mut Budget,
    m: &mut Model,
) -> Vec<(Joint, Model)> {
    let first = placed.wings.first();
    let (z, operands, axis) = match placed.gear {
        Gear::None => return Vec::new(),
        Gear::Taildragger => (
            first.map_or(0.7, |wing| wing.z),
            [GEAR_OPERAND, GEAR_MIRROR_OPERAND],
            [0.0, 0.0, 1.0],
        ),
        Gear::Tricycle => (
            first.map_or(0.7, |wing| wing.z - 0.6 * wing.chord[0]),
            [GEAR_OPERAND; 2],
            [-1.0, 0.0, 0.0],
        ),
    };
    let mut joints = Vec::new();
    for ((leg, wheel_c), operand) in PROP_LEGS.into_iter().zip(PROP_WHEELS).zip(operands) {
        if let Some(joint) = main_leg(placed, b, budget, m, z, axis, leg, wheel_c, operand) {
            joints.push(joint);
        }
    }
    if placed.gear == Gear::Tricycle
        && let Some(f) = placed.fuselage
    {
        let nose_z = f.z[1] - 0.08;
        let top_y = f.y.max(WHEEL_RADIUS);
        let radius = WHEEL_RADIUS * b.height();
        let w = Wheel {
            radius,
            width: radius * 0.6,
            sides: 12,
            hub: 0.45,
        };
        let mut child = box_model(
            b,
            [0.495, WHEEL_RADIUS, nose_z - 0.005],
            [0.505, top_y, nose_z + 0.005],
            paint(Ramp::Black),
            Look::Flat,
        );
        child.push(wheel(
            b.point_at([0.5, WHEEL_RADIUS, nose_z]),
            w,
            Side::E,
            swatch::TYRE,
            swatch::GREY,
        ));
        if budget.spend(child.tris()) {
            joints.push((
                Joint {
                    pivot: b.point_at([0.5, top_y, nose_z]),
                    axis: [-1.0, 0.0, 0.0],
                    operand: GEAR_MIRROR_OPERAND,
                },
                child,
            ));
        }
    }
    joints
}
