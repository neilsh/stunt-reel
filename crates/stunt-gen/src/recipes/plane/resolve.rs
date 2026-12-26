//! Resolves a [`PlaneSpec`]'s relative placements (#1905) into unit-box positions for the
//! recipe.

use super::spec::{
    CanopyKind, Engine, EngineKind, EngineOn, EnginePart, Fuselage, Gear, Hull, Markings, Pilot,
    PlaneSpec, Ramp, Tail, TailKind, Wing, WingPattern,
};

/// A wing placed in the unit box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct PlacedWing {
    /// Its root's height, as a share of the box's height.
    pub(super) y: f32,
    /// Its root leading edge's `z`, as a share of the box's depth.
    pub(super) z: f32,
    /// Its span tip to tip, as a share of the box's width.
    pub(super) span: f32,
    /// Its chord at the root and at the tip, as shares of the box's depth.
    pub(super) chord: [f32; 2],
    /// How far back the tip's leading edge sits behind the root's, as a share of the box's depth.
    pub(super) sweep: f32,
    /// How far up the tip sits above the root, as a share of the box's height.
    pub(super) dihedral: f32,
    /// A gull bend: the share of the half-span where it turns, and how far down it sits as a share of the box's height.
    pub(super) gull: Option<[f32; 2]>,
    /// Its paint.
    pub(super) paint: Ramp,
    /// A pattern painted over its upper faces.
    pub(super) pattern: Option<WingPattern>,
}

/// The canopy placed in the unit box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct PlacedCanopy {
    /// What it is.
    pub(super) kind: CanopyKind,
    /// Its back and front, as shares of the box's depth.
    pub(super) z: [f32; 2],
}

/// The radar dome placed in the unit box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct PlacedDome {
    /// Its centre's `z`, as a share of the box's depth.
    pub(super) z: f32,
    /// Its centre's height, as a share of the box's height.
    pub(super) y: f32,
    /// Its radius, as a share of the box's depth.
    pub(super) radius: f32,
    /// Its half-thickness, as a share of the box's height.
    pub(super) thickness: f32,
    /// Its paint.
    pub(super) paint: Ramp,
}

/// The tail with its chords in the unit box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct PlacedTail {
    /// Its arrangement.
    pub(super) kind: TailKind,
    /// The fin's height above the fuselage centreline, as a share of the box's height.
    pub(super) fin_height: f32,
    /// The fin's root chord, as a share of the box's depth.
    pub(super) fin_chord: f32,
    /// The tailplane's span, as a share of the box's width.
    pub(super) tailplane_span: f32,
    /// The tailplane's root chord, as a share of the box's depth.
    pub(super) tailplane_chord: f32,
    /// Its trailing end's `z`, as a share of the box's depth.
    pub(super) z: f32,
    /// The distance between twin fins, as a share of the box's width.
    pub(super) fin_spread: f32,
    /// How far outward each twin fin's top leans from its foot, as a share of the box's width.
    pub(super) fin_lean: f32,
    /// The fin's paint.
    pub(super) paint: Ramp,
}

/// An engine placed in the unit box: its axis's `x` and `y`, and the `z` of its front.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct PlacedEngine {
    /// What it is.
    pub(super) kind: EngineKind,
    /// Its axis's `x` and `y` and its front's `z`, as shares of the box's width, height and depth.
    pub(super) at: [f32; 3],
    /// Its nacelle's length, as a share of the box's depth.
    pub(super) length: f32,
    /// Its radius (a propeller's blade length), as a share of the box's height.
    pub(super) radius: f32,
    /// Its nacelle's radius, as a share of the box's height.
    pub(super) nacelle: f32,
    /// Its nacelle's paint.
    pub(super) paint: Option<Ramp>,
    /// Its intake spike's length, as a share of the box's depth.
    pub(super) spike: f32,
}

/// A whole plane placed in the unit box.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Placed {
    /// The fuselage, in shares of the box as [`Fuselage`] declares them.
    pub(super) fuselage: Option<Fuselage>,
    /// The canopy, placed in the unit box.
    pub(super) canopy: Option<PlacedCanopy>,
    /// The radar dome, placed in the unit box.
    pub(super) dome: Option<PlacedDome>,
    /// Every wing, placed in the unit box.
    pub(super) wings: Vec<PlacedWing>,
    /// Flat-faceted hulls, in unit-box shares as [`Hull`] declares them.
    pub(super) hulls: Vec<Hull>,
    /// Whether struts join each pair of stacked wings.
    pub(super) struts: bool,
    /// The tail, placed in the unit box.
    pub(super) tail: Option<PlacedTail>,
    /// Every engine, placed in the unit box.
    pub(super) engines: Vec<PlacedEngine>,
    /// The landing gear.
    pub(super) gear: Gear,
    /// Painted markings, as the spec writes them.
    pub(super) markings: Markings,
    /// A second plane riding over the fuselage, placed in the unit box.
    pub(super) rider: Option<PlacedRider>,
    /// A pilot figure, in unit-box shares as [`Pilot`] declares them.
    pub(super) pilot: Option<Pilot>,
}

/// A rider placed over its host: its box in the host's unit box, the host fuselage's centreline
/// and top `y`,
/// and the rider's own parts in its box.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct PlacedRider {
    /// Its box's low corner, as shares of the host box's width, height and depth.
    pub(super) lo: [f32; 3],
    /// Its box's high corner, in the same shares.
    pub(super) hi: [f32; 3],
    /// The host fuselage's centreline height, as a share of the host box's height.
    pub(super) host_mid: f32,
    /// The host fuselage's top, as a share of the host box's height.
    pub(super) host_top: f32,
    /// How many struts join the two centrelines.
    pub(super) struts: u8,
    /// The rider plane, placed in its own unit box.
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
#[must_use]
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

#[cfg(test)]
mod tests {
    use super::*;

    /// A fuselage from tail `z` 0, a bubble canopy and one wing.
    const PLANE: &str = "[fuselage]\nz = [0.0, 1.0]\ny = 0.36\nhalf_width = 0.065\n\
        half_height = 0.13\n[canopy]\nkind = \"bubble\"\nalong = [0.55, 0.8]\n\
        [[wings]]\nmount = -0.3\nalong = 0.65\nspan = 1.0\nchord = [0.4, 0.1]\nsweep = 0.43\n";

    fn spec(toml: &str) -> PlaneSpec {
        toml::from_str(toml).expect("the spec parses")
    }

    fn engine_on(wing: u8) -> Engine {
        Engine {
            kind: EngineKind::Jet,
            on: EngineOn::Wing(wing),
            at: [0.5, -0.05, 0.02],
            mirror: true,
            length: 0.2,
            radius: 0.1,
            nacelle: None,
            paint: None,
            spike: 0.0,
        }
    }

    #[test]
    fn a_wing_engine_follows_its_wing_and_a_canopy_its_fuselage() {
        let mut plane = spec(PLANE);
        plane.wings[0].along = 0.5;
        plane.engines = vec![engine_on(0)];
        let before = place(&plane).engines;
        plane.wings[0].along = 0.6;
        plane.wings[0].mount = -1.0;
        let after = place(&plane).engines;
        assert_eq!(after.len(), 2, "a mirrored engine is two");
        for (b, a) in before.iter().zip(&after) {
            assert!((a.at[2] - b.at[2] - 0.1).abs() < 1e-6, "{b:?} -> {a:?}");
            assert!(a.at[1] < b.at[1], "lowering the wing lowers its engine");
        }
        assert!(
            (after[0].at[0] + after[1].at[0] - 1.0).abs() < 1e-6,
            "mirrored across the centreline"
        );

        let canopy_before = place(&plane).canopy.expect("a canopy").z;
        if let Some(f) = plane.fuselage.as_mut() {
            f.z = [0.2, 1.0];
        }
        let canopy_after = place(&plane).canopy.expect("a canopy").z;
        assert!(
            canopy_after[0] > canopy_before[0],
            "the canopy moves with the fuselage"
        );
    }

    #[test]
    fn a_mount_past_one_half_height_rests_on_the_fuselage_plus_its_gap() {
        let mut plane = spec(PLANE);
        plane.wings[0].mount = 3.0;
        plane.wings[0].gap = 0.1;
        let y = place(&plane).wings[0].y;
        assert!((y - (0.36 + 0.13 + 0.1)).abs() < 1e-6, "{y}");
    }

    #[test]
    fn an_engine_on_a_missing_wing_is_dropped() {
        let mut plane = spec("");
        plane.engines = vec![engine_on(3)];
        assert!(place(&plane).engines.is_empty());
    }

    #[test]
    fn a_rider_sits_above_its_host_and_needs_a_fuselage() {
        let row = "[rider]\nalong = [0.2, 0.7]\nspan = 0.4\nheight = 0.3\ngap = 0.3\n\
            [rider.plane.rider]\nalong = [0.0, 1.0]\nspan = 1.0\nheight = 1.0\n\
            [rider.plane.rider.plane]\n";
        let placed = place(&spec(&format!("{PLANE}{row}")));
        let rider = placed.rider.expect("a placed rider");
        assert!(rider.plane.rider.is_none(), "a rider's rider is dropped");
        assert!(rider.lo[1] > rider.host_top);
        assert!(
            place(&spec(row)).rider.is_none(),
            "no host fuselage, no rider"
        );
    }
}
