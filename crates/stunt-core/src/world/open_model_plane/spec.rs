//! A plane's open-model parameters (issues #1884, #1905): our own description of a plane's parts,
//! read as a `plane` recipe row's params from `data/open/packs/stunt-gen/plane.toml`, in shares
//! of the prop's measured box (the recipe shrinks or grows the plane to fill it). No game geometry.
//!
//! Unit-box axes: `x` across (span, `0.5` on the centreline), `y` up, `z` tail (`0`) to nose (`1`).
//!
//! Parts hang off one another so that changing one part carries the parts on it (#1905). The
//! fuselage frame measures `along` the fuselage (its tail end `0`, its nose `1`) and in
//! half-heights from its centreline; a plane with no fuselage uses the box (`along` is `z`, the
//! centreline at `y = 0`, a half-height of `1`). Wings sit in that frame, the canopy and tail on
//! the fuselage, and each engine on the nose, the fuselage or a wing.

use std::fmt;
use std::str::FromStr;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// A palette ramp (`[I3]`) a part is painted on, by name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[cfg_attr(
    feature = "serde",
    derive(Serialize, Deserialize),
    serde(rename_all = "kebab-case")
)]
pub enum Ramp {
    /// Light grey to white.
    #[default]
    White,
    /// Mid grey.
    Grey,
    /// Near black.
    Black,
    /// Red.
    Red,
    /// Yellow and tan.
    Yellow,
    /// Olive drab.
    Olive,
    /// Grass green.
    Green,
    /// Blue.
    Blue,
    /// Dark glazing.
    Glass,
}

/// The cross-section shape of the fuselage along its length.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[cfg_attr(
    feature = "serde",
    derive(Serialize, Deserialize),
    serde(rename_all = "kebab-case")
)]
pub enum Profile {
    /// Deep at the cockpit, tapering to a thin tail: piston fighters and light planes.
    #[default]
    Fighter,
    /// Even width almost to the tail, rounded nose: airliners and transports.
    Tube,
    /// Long and thin, pointed: jets.
    Slim,
}

/// What closes the fuselage's front.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[cfg_attr(
    feature = "serde",
    derive(Serialize, Deserialize),
    serde(rename_all = "kebab-case")
)]
pub enum Nose {
    /// A blunt cowl with a spinner (a nose propeller sits here).
    #[default]
    Cowl,
    /// A sharp point.
    Point,
    /// A rounded blunt end.
    Round,
}

/// The fuselage: a loft along `z`.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(
    feature = "serde",
    derive(Serialize, Deserialize),
    serde(deny_unknown_fields)
)]
pub struct Fuselage {
    /// Tail end and nose end along `z`.
    pub z: [f32; 2],
    /// Centreline height `y` at its deepest section.
    pub y: f32,
    /// Widest half-width (share of `x`).
    pub half_width: f32,
    /// Deepest half-height (share of `y`).
    pub half_height: f32,
    /// How its section changes along its length.
    #[cfg_attr(feature = "serde", serde(default))]
    pub profile: Profile,
    /// Its front end.
    #[cfg_attr(feature = "serde", serde(default))]
    pub nose: Nose,
    /// Its paint.
    #[cfg_attr(feature = "serde", serde(default))]
    pub paint: Ramp,
}

/// The canopy or cabin glazing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[cfg_attr(
    feature = "serde",
    derive(Serialize, Deserialize),
    serde(rename_all = "kebab-case")
)]
pub enum CanopyKind {
    /// A raised bubble on top of the fuselage.
    #[default]
    Bubble,
    /// A strip of windows along each side (airliners).
    Windows,
    /// No glazing drawn.
    None,
}

/// The canopy, over a span of the fuselage.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(
    feature = "serde",
    derive(Serialize, Deserialize),
    serde(deny_unknown_fields)
)]
pub struct Canopy {
    /// What it is.
    #[cfg_attr(feature = "serde", serde(default))]
    pub kind: CanopyKind,
    /// Its back and front, as shares of the fuselage's length from its tail end.
    pub along: [f32; 2],
}

/// A radar dome: a flat disc on a pylon above the fuselage (E-3 Sentry).
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(
    feature = "serde",
    derive(Serialize, Deserialize),
    serde(deny_unknown_fields)
)]
pub struct Dome {
    /// Its centre, as a share of the fuselage's length from its tail end.
    pub along: f32,
    /// Its centre's height in fuselage half-heights above the centreline.
    pub height: f32,
    /// Its radius (share of `z`).
    pub radius: f32,
    /// Its half-thickness (share of `y`).
    pub thickness: f32,
    /// Its paint.
    pub paint: Ramp,
}

/// A pattern painted over a wing's upper faces (#2349), alternating between two colours.
///
/// `cells[0]` columns run along each panel's span, root to tip (a gull wing's inner and outer
/// panels each), by `cells[1]` rows along the chord, the first colour at the root's leading
/// edge: a checker when both exceed 1, chordwise bands when `cells[0]` is 1, spanwise stripes
/// when `cells[1]` is 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(
    feature = "serde",
    derive(Serialize, Deserialize),
    serde(deny_unknown_fields)
)]
pub struct WingPattern {
    /// The two colours, alternating.
    pub colours: [Ramp; 2],
    /// Columns along each panel's span and rows along the chord; `0` counts as `1`.
    pub cells: [u8; 2],
}

/// One lifting surface pair (both sides), as a flat closed slab.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(
    feature = "serde",
    derive(Serialize, Deserialize),
    serde(deny_unknown_fields)
)]
pub struct Wing {
    /// Its root's height in fuselage half-heights above the centreline, `-1` (low wing) to `1`
    /// (high wing); a value past `±1` counts as `±1`.
    pub mount: f32,
    /// Added to the height [`Wing::mount`] gives (share of `y`). With `mount` at `±1` it lifts a
    /// parasol or stacked wing clear of the fuselage's top, or drops it below its bottom.
    #[cfg_attr(feature = "serde", serde(default))]
    pub gap: f32,
    /// Its root's leading edge, as a share of the fuselage's length from its tail end.
    pub along: f32,
    /// Total span, tip to tip (share of `x`).
    pub span: f32,
    /// Chord at the root and at the tip (share of `z`).
    pub chord: [f32; 2],
    /// How far back the tip's leading edge sits behind the root's (share of `z`); negative
    /// sweeps forward.
    #[cfg_attr(feature = "serde", serde(default))]
    pub sweep: f32,
    /// How far up the tip sits above the root (share of `y`); negative for anhedral.
    #[cfg_attr(feature = "serde", serde(default))]
    pub dihedral: f32,
    /// A gull bend: the share of the half-span where the wing turns from going down to going
    /// out, and how far down the bend sits (share of `y`). `None` for a straight wing.
    #[cfg_attr(feature = "serde", serde(default))]
    pub gull: Option<[f32; 2]>,
    /// Its paint.
    #[cfg_attr(feature = "serde", serde(default))]
    pub paint: Ramp,
    /// A pattern painted over its upper faces; a patterned wing has no wingtips or wing
    /// insignia painted over it.
    #[cfg_attr(feature = "serde", serde(default))]
    pub pattern: Option<WingPattern>,
}

/// A closed, flat-faceted body mirrored about `x = 0.5`: a flying wing, a faceted jet, a chined
/// forebody.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(
    feature = "serde",
    derive(Serialize, Deserialize),
    serde(deny_unknown_fields)
)]
pub struct Hull {
    /// Its paint.
    #[cfg_attr(feature = "serde", serde(default))]
    pub paint: Ramp,
    /// The unit `y` of the sharp rim between its upper and lower facets.
    pub edge: f32,
    /// Cross-sections, centreline first, each `[u, le, te, crest, top, bottom]`: `u` is the
    /// distance from the centreline (share of `x`), `le`/`te` the unit `z` of the leading and
    /// trailing edges, `crest` the `z` of the ridge between them, and `top`/`bottom` that ridge's
    /// unit `y` above and below.
    pub stations: Vec<[f32; 6]>,
}

/// The tail's arrangement.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[cfg_attr(
    feature = "serde",
    derive(Serialize, Deserialize),
    serde(rename_all = "kebab-case")
)]
pub enum TailKind {
    /// One fin on the centreline, the tailplane at its foot.
    #[default]
    Conventional,
    /// One fin, the tailplane on its top.
    T,
    /// Two fins, at the tailplane's tips unless [`Tail::fin_spread`] is set.
    Twin,
    /// No tail (flying wings, hang gliders).
    None,
}

/// The tail.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(
    feature = "serde",
    derive(Serialize, Deserialize),
    serde(deny_unknown_fields)
)]
pub struct Tail {
    /// Its arrangement.
    #[cfg_attr(feature = "serde", serde(default))]
    pub kind: TailKind,
    /// The fin's height above the fuselage centreline (share of `y`).
    pub fin_height: f32,
    /// The fin's root chord (share of the fuselage's length); its leading edge sweeps back to
    /// the top.
    pub fin_chord: f32,
    /// The tailplane's span (share of `x`); `0` for none. With no tailplane, it still spreads twin
    /// fins that set no `fin_spread`.
    pub tailplane_span: f32,
    /// The tailplane's root chord (share of the fuselage's length); `0` for none.
    pub tailplane_chord: f32,
    /// Where the tail's trailing end sits, as a share of the fuselage's length from its tail end;
    /// negative behind it, on booms (P-38).
    #[cfg_attr(feature = "serde", serde(default))]
    pub along: f32,
    /// The distance between twin fins (share of `x`); the tailplane's span when unset.
    #[cfg_attr(feature = "serde", serde(default))]
    pub fin_spread: Option<f32>,
    /// How far outward each twin fin's top leans from its foot (share of `x`).
    #[cfg_attr(feature = "serde", serde(default))]
    pub fin_lean: f32,
    /// The fin's paint.
    #[cfg_attr(feature = "serde", serde(default))]
    pub paint: Ramp,
}

/// What an engine is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(
    feature = "serde",
    derive(Serialize, Deserialize),
    serde(rename_all = "kebab-case")
)]
pub enum EngineKind {
    /// A propeller facing forward, with a nacelle behind it unless it sits on the nose.
    Prop,
    /// A propeller facing backward at the back of its nacelle.
    Pusher,
    /// A jet pod: a short open-looking cylinder.
    Jet,
}

/// A part an engine hangs on, other than a wing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(
    feature = "serde",
    derive(Serialize, Deserialize),
    serde(rename_all = "kebab-case")
)]
pub enum EnginePart {
    /// The fuselage's nose.
    Nose,
    /// The fuselage's side or top (tail-mounted jets, a pusher between wings).
    Fuselage,
}

/// What an engine hangs on: `"nose"`, `"fuselage"`, or a wing by its index in
/// [`PlaneSpec::wings`].
///
/// Text formats such as a plane recipe row write it untagged; binary ones, which cannot read an
/// untagged enum, write it tagged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum EngineOn {
    /// A wing, by index.
    Wing(u8),
    /// The nose or the fuselage.
    Part(EnginePart),
}

/// [`EngineOn`] as a plane recipe row writes it: a wing index or a part name.
#[cfg(feature = "serde")]
#[derive(Serialize, Deserialize)]
#[serde(untagged, remote = "EngineOn")]
enum EngineOnText {
    Wing(u8),
    Part(EnginePart),
}

/// Picks [`EngineOn`]'s form by whether the format is human-readable.
#[cfg(feature = "serde")]
mod engine_on_serde {
    use super::{EngineOn, EngineOnText};
    use serde::{Deserialize as _, Deserializer, Serialize as _, Serializer};

    #[expect(
        clippy::trivially_copy_pass_by_ref,
        reason = "serde's serialize_with signature"
    )]
    pub(super) fn serialize<S: Serializer>(on: &EngineOn, s: S) -> Result<S::Ok, S::Error> {
        if s.is_human_readable() {
            EngineOnText::serialize(on, s)
        } else {
            on.serialize(s)
        }
    }

    pub(super) fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<EngineOn, D::Error> {
        if d.is_human_readable() {
            EngineOnText::deserialize(d)
        } else {
            EngineOn::deserialize(d)
        }
    }
}

/// One engine.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(
    feature = "serde",
    derive(Serialize, Deserialize),
    serde(deny_unknown_fields)
)]
pub struct Engine {
    /// What it is.
    pub kind: EngineKind,
    /// What it hangs on.
    #[cfg_attr(feature = "serde", serde(with = "engine_on_serde"))]
    pub on: EngineOn,
    /// Where its axis and front sit on [`Engine::on`]. On the nose: `x` from the centreline
    /// (share of `x`), `y` in fuselage half-heights from the centreline, `z` from the nose
    /// (share of `z`). On the fuselage: the same `x` and `y`, and `z` as a share of the
    /// fuselage's length from its tail end. On a wing: `x` as a signed share of the wing's
    /// half-span, and `y` and `z` from the wing's leading edge at that station (shares of `y`
    /// and `z`), following its sweep and dihedral but not a gull bend.
    pub at: [f32; 3],
    /// Whether a second engine sits at the mirror image across the centreline.
    #[cfg_attr(feature = "serde", serde(default))]
    pub mirror: bool,
    /// Its nacelle's length (share of `z`); `0` for a nose propeller with no nacelle.
    #[cfg_attr(feature = "serde", serde(default))]
    pub length: f32,
    /// Its nacelle's radius and, for a propeller, its blade length (share of `y`).
    pub radius: f32,
    /// Its nacelle's radius as a share of [`Engine::radius`]; `1` when unset.
    #[cfg_attr(feature = "serde", serde(default))]
    pub nacelle: Option<f32>,
    /// Its nacelle's paint; the grey jet paint when unset.
    #[cfg_attr(feature = "serde", serde(default))]
    pub paint: Option<Ramp>,
    /// A jet intake spike's length (share of `z`); `0` for none.
    #[cfg_attr(feature = "serde", serde(default))]
    pub spike: f32,
}

/// The landing gear.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[cfg_attr(
    feature = "serde",
    derive(Serialize, Deserialize),
    serde(rename_all = "kebab-case")
)]
pub enum Gear {
    /// Two main wheels forward, the tail on the ground.
    #[default]
    Taildragger,
    /// Two main wheels behind the centre of the wing, one under the nose.
    Tricycle,
    /// Nothing below the plane.
    None,
}

/// A whole plane open model: parts placed in the unit box, fitted to the prop's box when drawn.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(
    feature = "serde",
    derive(Serialize, Deserialize),
    serde(deny_unknown_fields)
)]
pub struct PlaneSpec {
    /// The real aircraft the row was modelled on, for people; empty for a preset or a toy row.
    /// It changes no geometry.
    #[cfg_attr(feature = "serde", serde(default))]
    pub aircraft: String,
    /// The fuselage, or none for a flying wing or hang glider.
    #[cfg_attr(feature = "serde", serde(default))]
    pub fuselage: Option<Fuselage>,
    /// The canopy, if drawn.
    #[cfg_attr(feature = "serde", serde(default))]
    pub canopy: Option<Canopy>,
    /// A radar dome, if any.
    #[cfg_attr(feature = "serde", serde(default))]
    pub dome: Option<Dome>,
    /// Every wing, top to bottom: two for a biplane, three for a triplane.
    #[cfg_attr(feature = "serde", serde(default))]
    pub wings: Vec<Wing>,
    /// Flat-faceted hulls mirrored about the centreline.
    #[cfg_attr(feature = "serde", serde(default))]
    pub hulls: Vec<Hull>,
    /// Interplane struts: whether struts join each pair of stacked wings.
    #[cfg_attr(feature = "serde", serde(default))]
    pub struts: bool,
    /// The tail, if any.
    #[cfg_attr(feature = "serde", serde(default))]
    pub tail: Option<Tail>,
    /// The engines.
    #[cfg_attr(feature = "serde", serde(default))]
    pub engines: Vec<Engine>,
    /// The landing gear.
    #[cfg_attr(feature = "serde", serde(default))]
    pub gear: Gear,
    /// Painted markings, drawn in the decal pass (`[I5]`) over the parts.
    #[cfg_attr(feature = "serde", serde(default))]
    pub markings: Markings,
    /// A second plane carried above the fuselage on struts (Shuttle on 747, #1926).
    #[cfg_attr(feature = "serde", serde(default))]
    pub rider: Option<Box<Rider>>,
    /// A pilot figure in the open, for planes with no cockpit to hide one (#2349).
    #[cfg_attr(feature = "serde", serde(default))]
    pub pilot: Option<Pilot>,
}

/// How a [`Pilot`] lies.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[cfg_attr(
    feature = "serde",
    derive(Serialize, Deserialize),
    serde(rename_all = "kebab-case")
)]
pub enum Pose {
    /// Upright on a seat, legs forward, hands on a stick before the chest.
    #[default]
    Seated,
    /// Face down along the plane, head forward, hanging by a strap from the wing above it, hands
    /// on a control bar (hang gliders).
    Prone,
}

/// A pilot figure: a few closed boxes, a head-to-foot length in proportion to its box.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(
    feature = "serde",
    derive(Serialize, Deserialize),
    serde(deny_unknown_fields)
)]
pub struct Pilot {
    /// How it lies.
    #[cfg_attr(feature = "serde", serde(default))]
    pub pose: Pose,
    /// Its hips, in box shares.
    pub at: [f32; 3],
    /// Its head-to-foot length (share of `z`).
    pub size: f32,
    /// Its suit's paint.
    pub suit: Ramp,
    /// Its helmet's paint.
    pub helmet: Ramp,
}

/// A second plane riding on its host's fuselage on struts, built from its own spec into a box
/// over the host's fuselage. Needs a host fuselage; a rider's own rider is not drawn.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(
    feature = "serde",
    derive(Serialize, Deserialize),
    serde(deny_unknown_fields)
)]
pub struct Rider {
    /// The rider's tail end and nose, as shares of the host fuselage's length from its tail end.
    pub along: [f32; 2],
    /// The rider box's width (share of the host's `x`), centred.
    pub span: f32,
    /// The rider box's height (share of the host's `y`).
    pub height: f32,
    /// The gap from the host fuselage's top to the rider box's bottom, in host half-heights.
    #[cfg_attr(feature = "serde", serde(default))]
    pub gap: f32,
    /// Struts from the host's centreline to the rider's, spread along the rider's middle.
    #[cfg_attr(feature = "serde", serde(default))]
    pub struts: u8,
    /// The rider itself, in its own unit box.
    pub plane: PlaneSpec,
}

/// A national insignia's design.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[cfg_attr(
    feature = "serde",
    derive(Serialize, Deserialize),
    serde(rename_all = "kebab-case")
)]
pub enum InsigniaKind {
    /// Concentric discs, outermost colour first; one colour is a plain disc.
    #[default]
    Roundel,
    /// A five-pointed star of the last colour, on a disc of the first when there are two or
    /// more; colours between them are unused.
    Star,
    /// A straight-armed cross: an outline of the first colour around a cross of the last.
    Cross,
}

/// Where the insignia is painted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[cfg_attr(
    feature = "serde",
    derive(Serialize, Deserialize),
    serde(rename_all = "kebab-case")
)]
pub enum InsigniaOn {
    /// Both sides of the fuselage and over both wing tips.
    #[default]
    Both,
    /// Both sides of the fuselage only.
    Fuselage,
    /// Over the wing tips only.
    Wings,
}

/// A national insignia.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(
    feature = "serde",
    derive(Serialize, Deserialize),
    serde(deny_unknown_fields)
)]
pub struct Insignia {
    /// Its design.
    #[cfg_attr(feature = "serde", serde(default))]
    pub kind: InsigniaKind,
    /// Its colours, outermost first.
    pub colours: Vec<Ramp>,
    /// Where it is painted.
    #[cfg_attr(feature = "serde", serde(default))]
    pub on: InsigniaOn,
    /// Its station along the fuselage (share of its length from the tail end).
    #[cfg_attr(feature = "serde", serde(default = "default_insignia_along"))]
    pub along: f32,
    /// Its station over a wing's outer panel (share of the span from root to tip).
    #[cfg_attr(feature = "serde", serde(default = "default_insignia_span"))]
    pub span: f32,
}

impl Default for Insignia {
    fn default() -> Self {
        Self {
            kind: InsigniaKind::default(),
            colours: Vec::new(),
            on: InsigniaOn::default(),
            along: default_insignia_along(),
            span: default_insignia_span(),
        }
    }
}

/// The wing station an insignia sits at unless a row says otherwise.
const fn default_insignia_span() -> f32 {
    0.7
}

/// The fuselage station an insignia sits at unless a row says otherwise.
const fn default_insignia_along() -> f32 {
    0.3
}

/// A plane's painted markings (#1962): national insignia and livery, from photographs of the
/// real aircraft; no game art.
#[derive(Clone, Debug, PartialEq, Default)]
#[cfg_attr(
    feature = "serde",
    derive(Serialize, Deserialize),
    serde(deny_unknown_fields)
)]
pub struct Markings {
    /// The national insignia, if any.
    #[cfg_attr(feature = "serde", serde(default))]
    pub insignia: Option<Insignia>,
    /// Vertical bands across the fin, front to back.
    #[cfg_attr(feature = "serde", serde(default))]
    pub fin_flash: Vec<Ramp>,
    /// A band across the fin's upper part.
    #[cfg_attr(feature = "serde", serde(default))]
    pub fin_band: Option<Ramp>,
    /// A stripe along each side of the fuselage.
    #[cfg_attr(feature = "serde", serde(default))]
    pub cheatline: Option<Ramp>,
    /// The outer ends of each wing, over it.
    #[cfg_attr(feature = "serde", serde(default))]
    pub wingtips: Option<Ramp>,
    /// A code or number on each fuselage side, invented in the real aircraft's style (#1961).
    #[cfg_attr(feature = "serde", serde(default))]
    pub code: Option<Code>,
    /// The code's paint.
    #[cfg_attr(feature = "serde", serde(default))]
    pub code_paint: Ramp,
    /// Thin dark rings round the fuselage, spaced by the plane's family; none when unset.
    #[cfg_attr(feature = "serde", serde(default))]
    pub panel_lines: Option<PanelLines>,
    /// A panel on top of the nose from the canopy forward.
    #[cfg_attr(feature = "serde", serde(default))]
    pub anti_glare: Option<Ramp>,
}

/// Where a plane's panel lines ring its fuselage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(
    feature = "serde",
    derive(Serialize, Deserialize),
    serde(rename_all = "kebab-case")
)]
pub enum PanelLines {
    /// Evenly spaced section joins along a stressed-skin jet.
    Jet,
    /// A pair at the cowl, one at the wing root and one at the tail of a piston warbird.
    Prop,
}

impl PanelLines {
    /// The rings' places, as shares of the fuselage's length from tail 0 to nose 1.
    #[must_use]
    pub const fn along(self) -> &'static [f32] {
        match self {
            Self::Jet => &[0.16, 0.32, 0.48, 0.84],
            Self::Prop => &[0.14, 0.44, 0.80, 0.88],
        }
    }
}

/// A painted code: one to [`Code::MAX_LEN`] of `A`-`Z`, `0`-`9` and `-`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(
    feature = "serde",
    derive(Serialize, Deserialize),
    serde(try_from = "String", into = "String")
)]
pub struct Code(String);

impl Code {
    /// The most characters a code holds.
    pub const MAX_LEN: usize = 8;
    /// The made-up nationality mark every committed code starts with: the ITU allocates no
    /// call-sign prefix beginning with Q (kept for Q codes), so no state registers aircraft under it.
    pub const FICTIONAL_PREFIX: &str = "Q-";

    /// Its characters.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    fn validate(text: &str) -> Result<(), CodeError> {
        let fits = (1..=Self::MAX_LEN).contains(&text.chars().count())
            && text
                .chars()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '-');
        if fits {
            Ok(())
        } else {
            Err(CodeError(text.to_owned()))
        }
    }
}

/// Why a string is not a [`Code`].
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("code {0:?} is not 1 to {max} of A-Z, 0-9 and -", max = Code::MAX_LEN)]
pub struct CodeError(String);

impl TryFrom<&str> for Code {
    type Error = CodeError;

    fn try_from(text: &str) -> Result<Self, Self::Error> {
        Self::validate(text)?;
        Ok(Self(text.to_owned()))
    }
}

impl TryFrom<String> for Code {
    type Error = CodeError;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        Self::validate(&text)?;
        Ok(Self(text))
    }
}

impl FromStr for Code {
    type Err = CodeError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::try_from(text)
    }
}

impl fmt::Display for Code {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<Code> for String {
    fn from(code: Code) -> Self {
        code.0
    }
}

impl Markings {
    /// Whether it paints nothing.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_code_parses_displays_and_round_trips() {
        let code: Code = "Q-AB12".parse().expect("a valid code");
        assert_eq!(code.as_str(), "Q-AB12");
        assert_eq!(code.to_string(), "Q-AB12");
        assert_eq!(Code::try_from("Q-AB12"), Ok(code.clone()));
        assert_eq!(Code::try_from("Q-AB12".to_owned()), Ok(code.clone()));
        assert_eq!(String::from(code), "Q-AB12");
        let max: Code = "Q-AB1234".parse().expect("max-length code");
        assert_eq!(max.to_string(), "Q-AB1234");
        for bad in ["", "q-ab12", "Q_AB12", "ABCDEFGHI", "É"] {
            let want = Err(format!("code {bad:?} is not 1 to 8 of A-Z, 0-9 and -"));
            let message = |e: CodeError| e.to_string();
            assert_eq!(bad.parse::<Code>().map_err(message), want, "{bad:?}");
            assert_eq!(Code::try_from(bad).map_err(message), want, "{bad:?}");
            assert_eq!(
                Code::try_from(bad.to_owned()).map_err(message),
                want,
                "{bad:?}"
            );
        }
    }
}
