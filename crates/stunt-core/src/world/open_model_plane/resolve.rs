//! Resolves a [`PlaneSpec`]'s relative placements (#1905) into unit-box positions for the
//! builder.

use super::{
    CanopyKind, Engine, EngineKind, EngineOn, EnginePart, Fuselage, Gear, Hull, Markings, Pilot,
    PlaneSpec, Ramp, Tail, TailKind, Wing, WingPattern,
};

/// A wing placed in the unit box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct PlacedWing {
    pub(super) y: f32,
    pub(super) z: f32,
    pub(super) span: f32,
    pub(super) chord: [f32; 2],
    pub(super) sweep: f32,
    pub(super) dihedral: f32,
    pub(super) gull: Option<[f32; 2]>,
    pub(super) paint: Ramp,
    pub(super) pattern: Option<WingPattern>,
}

/// The canopy placed in the unit box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct PlacedCanopy {
    pub(super) kind: CanopyKind,
    pub(super) z: [f32; 2],
}

/// The radar dome placed in the unit box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct PlacedDome {
    pub(super) z: f32,
    pub(super) y: f32,
    pub(super) radius: f32,
    pub(super) thickness: f32,
    pub(super) paint: Ramp,
}

/// The tail with its chords in the unit box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct PlacedTail {
    pub(super) kind: TailKind,
    pub(super) fin_height: f32,
    pub(super) fin_chord: f32,
    pub(super) tailplane_span: f32,
    pub(super) tailplane_chord: f32,
    /// Its trailing end's `z`.
    pub(super) z: f32,
    pub(super) fin_spread: f32,
    pub(super) fin_lean: f32,
    pub(super) paint: Ramp,
}

/// An engine placed in the unit box: its axis's `x` and `y`, and the `z` of its front.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct PlacedEngine {
    pub(super) kind: EngineKind,
    pub(super) at: [f32; 3],
    pub(super) length: f32,
    pub(super) radius: f32,
    pub(super) nacelle: f32,
    pub(super) paint: Option<Ramp>,
    pub(super) spike: f32,
}

/// A whole plane placed in the unit box.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Placed {
    pub(super) fuselage: Option<Fuselage>,
    pub(super) canopy: Option<PlacedCanopy>,
    pub(super) dome: Option<PlacedDome>,
    pub(super) wings: Vec<PlacedWing>,
    pub(super) hulls: Vec<Hull>,
    pub(super) struts: bool,
    pub(super) tail: Option<PlacedTail>,
    pub(super) engines: Vec<PlacedEngine>,
    pub(super) gear: Gear,
    pub(super) markings: Markings,
    pub(super) rider: Option<PlacedRider>,
    pub(super) pilot: Option<Pilot>,
}

/// A rider placed over its host: its box in the host's unit box, the host fuselage's centreline
/// and top `y`,
/// and the rider's own parts in its box.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct PlacedRider {
    pub(super) lo: [f32; 3],
    pub(super) hi: [f32; 3],
    pub(super) host_mid: f32,
    pub(super) host_top: f32,
    pub(super) struts: u8,
    pub(super) plane: Box<Placed>,
}

/// Places `spec`'s rider over its fuselage; none without a fuselage. The rider's own rider is
/// dropped.
fn place_rider(spec: &PlaneSpec) -> Option<PlacedRider> {
    let (rider, f) = (spec.rider.as_deref()?, spec.fuselage.as_ref()?);
    let frame = Frame::of(Some(f));
    let host_top = frame.y(1.0);
    let bottom = frame.y(1.0 + rider.gap);
    let plane = PlaneSpec {
        rider: None,
        ..rider.plane.clone()
    };
    Some(PlacedRider {
        lo: [0.5 - 0.5 * rider.span, bottom, frame.z(rider.along[0])],
        hi: [
            0.5 + 0.5 * rider.span,
            bottom + rider.height,
            frame.z(rider.along[1]),
        ],
        host_mid: f.y,
        host_top,
        struts: rider.struts,
        plane: Box::new(place(&plane)),
    })
}

/// The fuselage frame: tail end and length along `z`, centreline `y`, half-height.
struct Frame {
    z0: f32,
    length: f32,
    y: f32,
    half_height: f32,
}

impl Frame {
    fn of(fuselage: Option<&Fuselage>) -> Self {
        fuselage.map_or(
            Self {
                z0: 0.0,
                length: 1.0,
                y: 0.0,
                half_height: 1.0,
            },
            |f| Self {
                z0: f.z[0],
                length: f.z[1] - f.z[0],
                y: f.y,
                half_height: f.half_height,
            },
        )
    }

    fn z(&self, along: f32) -> f32 {
        self.z0 + along * self.length
    }

    fn y(&self, half_heights: f32) -> f32 {
        self.y + half_heights * self.half_height
    }
}

fn place_wing(frame: &Frame, w: &Wing) -> PlacedWing {
    PlacedWing {
        y: frame.y(w.mount.clamp(-1.0, 1.0)) + w.gap,
        z: frame.z(w.along),
        span: w.span,
        chord: w.chord,
        sweep: w.sweep,
        dihedral: w.dihedral,
        gull: w.gull,
        paint: w.paint,
        pattern: w.pattern,
    }
}

/// Unit-box `at` of `e` on its part, mirrored across the centreline when `side` is `-1`; `None`
/// when it names a wing the plane lacks.
fn place_engine(frame: &Frame, wings: &[PlacedWing], e: &Engine, side: f32) -> Option<[f32; 3]> {
    let [x, y, z] = e.at;
    match e.on {
        EngineOn::Part(EnginePart::Nose) => Some([0.5 + side * x, frame.y(y), frame.z(1.0) + z]),
        EngineOn::Part(EnginePart::Fuselage) => Some([0.5 + side * x, frame.y(y), frame.z(z)]),
        EngineOn::Wing(i) => {
            let w = wings.get(usize::from(i))?;
            let share = side * x;
            Some([
                0.5 + share * w.span * 0.5,
                w.y + share.abs() * w.dihedral + y,
                w.z - share.abs() * w.sweep + z,
            ])
        }
    }
}

/// `spec` with every part placed in the unit box; an engine on a missing wing is dropped.
pub(super) fn place(spec: &PlaneSpec) -> Placed {
    let frame = Frame::of(spec.fuselage.as_ref());
    let wings: Vec<PlacedWing> = spec.wings.iter().map(|w| place_wing(&frame, w)).collect();
    let mut engines = Vec::new();
    for e in &spec.engines {
        let sides: &[f32] = if e.mirror { &[1.0, -1.0] } else { &[1.0] };
        for &side in sides {
            if let Some(at) = place_engine(&frame, &wings, e, side) {
                engines.push(PlacedEngine {
                    kind: e.kind,
                    at,
                    length: e.length,
                    radius: e.radius,
                    nacelle: e.radius * e.nacelle.unwrap_or(1.0),
                    paint: e.paint,
                    spike: e.spike,
                });
            }
        }
    }
    Placed {
        fuselage: spec.fuselage,
        canopy: spec.canopy.map(|c| PlacedCanopy {
            kind: c.kind,
            z: c.along.map(|a| frame.z(a)),
        }),
        dome: spec.dome.map(|d| PlacedDome {
            z: frame.z(d.along),
            y: frame.y(d.height),
            radius: d.radius,
            thickness: d.thickness,
            paint: d.paint,
        }),
        wings,
        hulls: spec.hulls.clone(),
        struts: spec.struts,
        tail: spec.tail.map(|t: Tail| PlacedTail {
            kind: t.kind,
            fin_height: t.fin_height,
            fin_chord: t.fin_chord * frame.length,
            tailplane_span: t.tailplane_span,
            tailplane_chord: t.tailplane_chord * frame.length,
            z: frame.z(t.along),
            fin_spread: t.fin_spread.unwrap_or(t.tailplane_span),
            fin_lean: t.fin_lean,
            paint: t.paint,
        }),
        engines,
        gear: spec.gear,
        markings: spec.markings.clone(),
        rider: place_rider(spec),
        pilot: spec.pilot,
    }
}
