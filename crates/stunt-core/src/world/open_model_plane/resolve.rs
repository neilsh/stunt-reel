//! Resolves a [`PlaneSpec`]'s relative placements (#1905) into unit-box positions for the
//! builder.

use super::{
    CanopyKind, Engine, EngineKind, EngineOn, EnginePart, Fuselage, Gear, Hull, Markings, Pilot,
    PlaneSpec, Ramp, Tail, TailKind, Wing, WingPattern,
};

/// A wing placed in the unit box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlacedWing {
    /// Its root's height, as a share of the box's height.
    pub y: f32,
    /// Its root leading edge's `z`, as a share of the box's depth.
    pub z: f32,
    /// Its span tip to tip, as a share of the box's width.
    pub span: f32,
    /// Its chord at the root and at the tip, as shares of the box's depth.
    pub chord: [f32; 2],
    /// How far back the tip's leading edge sits behind the root's, as a share of the box's depth.
    pub sweep: f32,
    /// How far up the tip sits above the root, as a share of the box's height.
    pub dihedral: f32,
    /// A gull bend: the share of the half-span where it turns, and how far down it sits as a share of the box's height.
    pub gull: Option<[f32; 2]>,
    /// Its paint.
    pub paint: Ramp,
    /// A pattern painted over its upper faces.
    pub pattern: Option<WingPattern>,
}

/// The canopy placed in the unit box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlacedCanopy {
    /// What it is.
    pub kind: CanopyKind,
    /// Its back and front, as shares of the box's depth.
    pub z: [f32; 2],
}

/// The radar dome placed in the unit box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlacedDome {
    /// Its centre's `z`, as a share of the box's depth.
    pub z: f32,
    /// Its centre's height, as a share of the box's height.
    pub y: f32,
    /// Its radius, as a share of the box's depth.
    pub radius: f32,
    /// Its half-thickness, as a share of the box's height.
    pub thickness: f32,
    /// Its paint.
    pub paint: Ramp,
}

/// The tail with its chords in the unit box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlacedTail {
    /// Its arrangement.
    pub kind: TailKind,
    /// The fin's height above the fuselage centreline, as a share of the box's height.
    pub fin_height: f32,
    /// The fin's root chord, as a share of the box's depth.
    pub fin_chord: f32,
    /// The tailplane's span, as a share of the box's width.
    pub tailplane_span: f32,
    /// The tailplane's root chord, as a share of the box's depth.
    pub tailplane_chord: f32,
    /// Its trailing end's `z`, as a share of the box's depth.
    pub z: f32,
    /// The distance between twin fins, as a share of the box's width.
    pub fin_spread: f32,
    /// How far outward each twin fin's top leans from its foot, as a share of the box's width.
    pub fin_lean: f32,
    /// The fin's paint.
    pub paint: Ramp,
}

/// An engine placed in the unit box: its axis's `x` and `y`, and the `z` of its front.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlacedEngine {
    /// What it is.
    pub kind: EngineKind,
    /// Its axis's `x` and `y` and its front's `z`, as shares of the box's width, height and depth.
    pub at: [f32; 3],
    /// Its nacelle's length, as a share of the box's depth.
    pub length: f32,
    /// Its nacelle's radius and, for a propeller, its blade length, as shares of the box's height.
    pub radius: f32,
    /// Its nacelle's radius, as a share of the box's height.
    pub nacelle: f32,
    /// Its nacelle's paint.
    pub paint: Option<Ramp>,
    /// Its intake spike's length, as a share of the box's depth.
    pub spike: f32,
}

/// A whole plane placed in the unit box.
#[derive(Clone, Debug, PartialEq)]
pub struct Placed {
    /// The fuselage, in shares of the box as [`Fuselage`] declares them.
    pub fuselage: Option<Fuselage>,
    /// The canopy, placed in the unit box.
    pub canopy: Option<PlacedCanopy>,
    /// The radar dome, placed in the unit box.
    pub dome: Option<PlacedDome>,
    /// Every wing, placed in the unit box.
    pub wings: Vec<PlacedWing>,
    /// Flat-faceted hulls, in unit-box shares as [`Hull`] declares them.
    pub hulls: Vec<Hull>,
    /// Whether struts join each pair of stacked wings.
    pub struts: bool,
    /// The tail, placed in the unit box.
    pub tail: Option<PlacedTail>,
    /// Every engine, placed in the unit box.
    pub engines: Vec<PlacedEngine>,
    /// The landing gear.
    pub gear: Gear,
    /// Painted markings, as the spec writes them.
    pub markings: Markings,
    /// A second plane riding over the fuselage, placed in the unit box.
    pub rider: Option<PlacedRider>,
    /// A pilot figure, in unit-box shares as [`Pilot`] declares them.
    pub pilot: Option<Pilot>,
}

/// A rider placed over its host: its box in the host's unit box, the host fuselage's centreline
/// and top `y`,
/// and the rider's own parts in its box.
#[derive(Clone, Debug, PartialEq)]
pub struct PlacedRider {
    /// Its box's low corner, as shares of the host box's width, height and depth.
    pub lo: [f32; 3],
    /// Its box's high corner, in the same shares.
    pub hi: [f32; 3],
    /// The host fuselage's centreline height, as a share of the host box's height.
    pub host_mid: f32,
    /// The host fuselage's top, as a share of the host box's height.
    pub host_top: f32,
    /// How many struts join the two centrelines.
    pub struts: u8,
    /// The rider plane, placed in its own unit box.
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
