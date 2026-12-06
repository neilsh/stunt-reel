//! The two built-in plane specs: a propeller fighter and a swept-wing jet.
//!
//! They approximate the fixed models [`super::PlaneKind`] drew before a [`super::PlaneSpec`]
//! described them, and are the defaults a prop's mapping falls back to.

#![cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the presets are wired to the plane mapping in the next step"
    )
)]
#![expect(
    unreachable_pub,
    reason = "the presets are re-exported through the private plane module"
)]

use super::{
    Canopy, CanopyKind, Engine, EngineKind, Fuselage, Gear, Nose, PlaneSpec, Profile, Ramp, Tail,
    TailKind, Wing,
};

/// A propeller fighter: a deep fighter fuselage, a straight wing, and a nose propeller.
#[must_use]
pub fn prop_preset() -> PlaneSpec {
    PlaneSpec {
        fuselage: Some(Fuselage {
            z: [0.0, 0.95],
            y: 0.38,
            half_width: 0.095,
            half_height: 0.18,
            profile: Profile::Fighter,
            nose: Nose::Cowl,
            paint: Ramp::White,
        }),
        canopy: Some(Canopy {
            kind: CanopyKind::Bubble,
            z: [0.6, 0.78],
        }),
        wings: vec![Wing {
            y: 0.5,
            z: 0.76,
            span: 1.0,
            chord: [0.21, 0.21],
            sweep: 0.0,
            dihedral: 0.0,
            gull: None,
            paint: Ramp::White,
        }],
        struts: false,
        tail: Some(Tail {
            kind: TailKind::Conventional,
            fin_height: 0.45,
            fin_chord: 0.16,
            tailplane_span: 0.4,
            tailplane_chord: 0.14,
            paint: Ramp::Red,
        }),
        engines: vec![Engine {
            kind: EngineKind::Prop,
            at: [0.5, 0.38, 0.95],
            length: 0.0,
            radius: 0.33,
        }],
        gear: Gear::Taildragger,
    }
}

/// A jet: a slim pointed fuselage, a swept wing, and no gear.
#[must_use]
pub fn jet_preset() -> PlaneSpec {
    PlaneSpec {
        fuselage: Some(Fuselage {
            z: [0.0, 1.0],
            y: 0.36,
            half_width: 0.065,
            half_height: 0.13,
            profile: Profile::Slim,
            nose: Nose::Point,
            paint: Ramp::White,
        }),
        canopy: Some(Canopy {
            kind: CanopyKind::Bubble,
            z: [0.55, 0.8],
        }),
        wings: vec![Wing {
            y: 0.32,
            z: 0.65,
            span: 1.0,
            chord: [0.4, 0.1],
            sweep: 0.43,
            dihedral: 0.0,
            gull: None,
            paint: Ramp::White,
        }],
        struts: false,
        tail: Some(Tail {
            kind: TailKind::Conventional,
            fin_height: 0.64,
            fin_chord: 0.22,
            tailplane_span: 0.4,
            tailplane_chord: 0.18,
            paint: Ramp::Red,
        }),
        engines: Vec::new(),
        gear: Gear::None,
    }
}
