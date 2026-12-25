//! Resolves a [`PlaneSpec`]'s relative placements (#1905) into unit-box positions for the
//! builder.

use super::{
    CanopyKind, Engine, EngineKind, EngineOn, EnginePart, Fuselage, Gear, Hull, Markings, Pilot,
    PlaneSpec, Ramp, Tail, TailKind, Wing, WingPattern,
};

/// A wing placed in the unit box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlacedWing {
    /// Its `y`, as the placed part reads it.
    pub y: f32,
    /// Its `z`, as the placed part reads it.
    pub z: f32,
    /// Its `span`, as the placed part reads it.
    pub span: f32,
    /// Its `chord`, as the placed part reads it.
    pub chord: [f32; 2],
    /// Its `sweep`, as the placed part reads it.
    pub sweep: f32,
    /// Its `dihedral`, as the placed part reads it.
    pub dihedral: f32,
    /// Its `gull`, as the placed part reads it.
    pub gull: Option<[f32; 2]>,
    /// Its `paint`, as the placed part reads it.
    pub paint: Ramp,
    /// Its `pattern`, as the placed part reads it.
    pub pattern: Option<WingPattern>,
}

/// The canopy placed in the unit box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlacedCanopy {
    /// Its `kind`, as the placed part reads it.
    pub kind: CanopyKind,
    /// Its `z`, as the placed part reads it.
    pub z: [f32; 2],
}

/// The radar dome placed in the unit box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlacedDome {
    /// Its `z`, as the placed part reads it.
    pub z: f32,
    /// Its `y`, as the placed part reads it.
    pub y: f32,
    /// Its `radius`, as the placed part reads it.
    pub radius: f32,
    /// Its `thickness`, as the placed part reads it.
    pub thickness: f32,
    /// Its `paint`, as the placed part reads it.
    pub paint: Ramp,
}

/// The tail with its chords in the unit box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlacedTail {
    /// Its `kind`, as the placed part reads it.
    pub kind: TailKind,
    /// Its `fin_height`, as the placed part reads it.
    pub fin_height: f32,
    /// Its `fin_chord`, as the placed part reads it.
    pub fin_chord: f32,
    /// Its `tailplane_span`, as the placed part reads it.
    pub tailplane_span: f32,
    /// Its `tailplane_chord`, as the placed part reads it.
    pub tailplane_chord: f32,
    /// Its trailing end's `z`.
    pub z: f32,
    /// Its `fin_spread`, as the placed part reads it.
    pub fin_spread: f32,
    /// Its `fin_lean`, as the placed part reads it.
    pub fin_lean: f32,
    /// Its `paint`, as the placed part reads it.
    pub paint: Ramp,
}

/// An engine placed in the unit box: its axis's `x` and `y`, and the `z` of its front.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlacedEngine {
    /// Its `kind`, as the placed part reads it.
    pub kind: EngineKind,
    /// Its `at`, as the placed part reads it.
    pub at: [f32; 3],
    /// Its `length`, as the placed part reads it.
    pub length: f32,
    /// Its `radius`, as the placed part reads it.
    pub radius: f32,
    /// Its `nacelle`, as the placed part reads it.
    pub nacelle: f32,
    /// Its `paint`, as the placed part reads it.
    pub paint: Option<Ramp>,
    /// Its `spike`, as the placed part reads it.
    pub spike: f32,
}

/// A whole plane placed in the unit box.
#[derive(Clone, Debug, PartialEq)]
pub struct Placed {
    /// Its `fuselage`, as the placed part reads it.
    pub fuselage: Option<Fuselage>,
    /// Its `canopy`, as the placed part reads it.
    pub canopy: Option<PlacedCanopy>,
    /// Its `dome`, as the placed part reads it.
    pub dome: Option<PlacedDome>,
    /// Its `wings`, as the placed part reads it.
    pub wings: Vec<PlacedWing>,
    /// Its `hulls`, as the placed part reads it.
    pub hulls: Vec<Hull>,
    /// Its `struts`, as the placed part reads it.
    pub struts: bool,
    /// Its `tail`, as the placed part reads it.
    pub tail: Option<PlacedTail>,
    /// Its `engines`, as the placed part reads it.
    pub engines: Vec<PlacedEngine>,
    /// Its `gear`, as the placed part reads it.
    pub gear: Gear,
    /// Its `markings`, as the placed part reads it.
    pub markings: Markings,
    /// Its `rider`, as the placed part reads it.
    pub rider: Option<PlacedRider>,
    /// Its `pilot`, as the placed part reads it.
    pub pilot: Option<Pilot>,
}

/// A rider placed over its host: its box in the host's unit box, the host fuselage's centreline
/// and top `y`,
/// and the rider's own parts in its box.
#[derive(Clone, Debug, PartialEq)]
pub struct PlacedRider {
    /// Its `lo`, as the placed part reads it.
    pub lo: [f32; 3],
    /// Its `hi`, as the placed part reads it.
    pub hi: [f32; 3],
    /// Its `host_mid`, as the placed part reads it.
    pub host_mid: f32,
    /// Its `host_top`, as the placed part reads it.
    pub host_top: f32,
    /// Its `struts`, as the placed part reads it.
    pub struts: u8,
    /// Its `plane`, as the placed part reads it.
    pub plane: Box<Placed>,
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
#[must_use]
pub fn place(spec: &PlaneSpec) -> Placed {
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
