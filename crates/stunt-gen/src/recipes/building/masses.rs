//! Internal mass design for `building` and the named non-building recipes (#2519, #2576): up to
//! four box masses with roofs, painted walls and a dressed front.
//!
//! Each mass is a rectangle, octagon, fan or half-ellipse on the floor plan with its own roof (flat, gable, hip, shed, cone or barrel), walls painted with window
//! strips or stripes, and on the front a door, a sign with lettering, an emblem or an awning.
//!
//! A design gives each mass's plan rectangle and height as box fractions read by eye, on the 0.05
//! grid unless `fine_plan` says thousandths; together they span the box, so the model fills it
//! without stretching.
//! Windows are paint on the wall faces, never geometry, and the budget decides between panes,
//! strips and none.
//! It is not itself a [`Recipe`](crate::recipe::Recipe).

#![expect(
    clippy::indexing_slicing,
    reason = "x, y and z of a `[f32; 3]` indexed by an axis in 0..3"
)]

use serde::Deserialize;

use super::trim::{self, Trim};
use crate::parts::bands::{Patch, checks, paint, stripes, windows};
use crate::parts::front::{SIGN, Shape, awning, door, emblem};
use crate::parts::roof::{Roof, roof};
use crate::parts::symbol::{Symbol, symbols};
use crate::parts::text::letters;
use crate::parts::wall::{Plan, facing, footprint, walls};
use crate::prelude::*;
use crate::solid::{facing as fan, taper_box};
use stunt_core::contracts::{GroundKind, WindowMode};

/// The fewest triangles the masses design draws recognisably.
pub(crate) const FLOOR: u32 = 10;

/// Paint in bands: stripes changing colour along `across`, or a chequer when `check`.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Bands {
    /// The colours, cycled.
    pub colours: Vec<Colour>,
    /// How many bands (a chequer's columns).
    pub n: u8,
    /// The axis the colour changes along; `y` stacks bands up a wall.
    #[serde(default = "across_x")]
    pub across: Axis,
    /// A chequer of `n` columns by `rows` rows instead.
    #[serde(default)]
    pub check: bool,
    /// A chequer's rows; `n` when 0.
    #[serde(default)]
    pub rows: u8,
}

const fn across_x() -> Axis {
    Axis::X
}

/// An emblem on a mass's front.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Emblem {
    /// Its shape.
    pub shape: Shape,
    /// Its colour.
    pub colour: Colour,
    /// Its middle, `[s, t]` fractions of the front wall (across, up).
    pub at: [f32; 2],
    /// Its side, a share of the wall's height.
    pub size: f32,
}

/// An awning over a mass's front.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Awning {
    /// Its colours: one plain, two or more striped.
    pub colours: Vec<Colour>,
    /// Stripes across it when it has two colours or more.
    #[serde(default = "awning_stripes")]
    pub stripes: u8,
    /// How far it reaches out, a share of the mass's depth: the wall stands back by as much.
    #[serde(default = "awning_depth")]
    pub depth: f32,
    /// Where it hangs, a share of the wall's height.
    #[serde(default = "awning_hang")]
    pub at: f32,
}

const fn awning_stripes() -> u8 {
    6
}
const fn awning_depth() -> f32 {
    0.2
}
const fn awning_hang() -> f32 {
    0.75
}

/// One box mass.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
#[expect(clippy::struct_excessive_bools, reason = "one switch per thing drawn")]
pub struct Mass {
    /// Its plan rectangle, `[x0, z0, x1, z1]` fractions of the box.
    #[serde(rename = "box")]
    pub rect: [f32; 4],
    /// Its height with its roof, a share of the box's.
    pub h: f32,
    /// Where it starts above the floor, a share of the box's height.
    #[serde(default)]
    pub y0: f32,
    /// A rectangle, octagon, fan or half-ellipse in it.
    #[serde(default)]
    pub plan: Plan,
    /// Its roof.
    #[serde(default)]
    pub roof: Roof,
    /// The roof's share of the mass's height; each roof kind's own when absent.
    #[serde(default)]
    pub pitch: Option<f32>,
    /// The ridge's axis; along the longer side when absent.
    #[serde(default)]
    pub ridge: Option<Axis>,
    /// The side a shed roof falls to; the row's front when absent.
    #[serde(default)]
    pub low: Option<Side>,
    /// Its wall colour; the row's when absent.
    #[serde(default)]
    pub wall: Option<Colour>,
    /// Its roof colour; the row's, else a darker wall, when absent.
    #[serde(default)]
    pub roof_colour: Option<Colour>,
    /// Its window colour; the row's when absent.
    #[serde(default)]
    pub windows: Option<Colour>,
    /// Its storeys of windows; the row's when absent, one when there are windows and this is 0.
    #[serde(default)]
    pub storeys: Option<u8>,
    /// Paint on its walls in place of windows.
    #[serde(default)]
    pub bands: Option<Bands>,
    /// Paint on a flat roof.
    #[serde(default)]
    pub roof_bands: Option<Bands>,
    /// A door on its front wall, in this colour.
    #[serde(default)]
    pub door: Option<Colour>,
    /// The door's `[s0, s1, t1]` on the front wall; a centred door when absent.
    #[serde(default)]
    pub door_at: Option<[f32; 3]>,
    /// A sign on its front wall, in this colour.
    #[serde(default)]
    pub sign: Option<Colour>,
    /// The sign's `[s0, t0, s1, t1]` on the front wall; a band across the top when absent.
    #[serde(default)]
    pub sign_at: Option<[f32; 4]>,
    /// Lettering on the sign.
    #[serde(default)]
    pub text: Option<String>,
    /// A symbol on the sign, in place of lettering.
    #[serde(default)]
    pub symbol: Option<Symbol>,
    /// The lettering's colour; one that reads on the sign when absent.
    #[serde(default)]
    pub ink: Option<Colour>,
    /// An emblem on its front wall.
    #[serde(default)]
    pub emblem: Option<Emblem>,
    /// An awning over its front wall.
    #[serde(default)]
    pub awning: Option<Awning>,
    /// Battlements along the top of a flat roof, inside the mass's height (#2565).
    #[serde(default)]
    pub crenel: bool,
    /// Draws no windows; set by designs, never by a row.
    #[serde(skip)]
    pub blank: bool,
    /// Separate windows on its front and back walls, each `[s0, t0, s1, t1]` of the wall, in
    /// the window colour even on a [`Mass::blank`] mass; set by designs, never by a row.
    #[serde(skip)]
    pub openings: &'static [[f32; 4]],
    /// Drawn in the mass's box in place of its walls and roof; set by designs, never by a row.
    #[serde(skip)]
    pub trim: Option<Trim>,
    /// Open ground (a lawn, plaza, drive, dirt patch, patio or paved lot): green, sand and dirt
    /// colours are marked as grass and sand, and any other colour as paving; set by designs, never by a row.
    #[serde(skip)]
    pub open_ground: bool,
    /// Lies on a ground slab, so draws no underside; set by designs, never by a row.
    #[serde(skip)]
    pub on_slab: bool,
}

/// What a building row says.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct BuildingParams {
    /// The wall colour.
    pub wall: Colour,
    /// The roof colour; a darker wall when absent.
    #[serde(default)]
    pub roof_colour: Option<Colour>,
    /// The window colour; none when absent.
    #[serde(default)]
    pub windows: Option<Colour>,
    /// Storeys of windows; one when there are windows and this is 0.
    #[serde(default)]
    pub storeys: u8,
    /// The side doors, signs, emblems and awnings face.
    #[serde(default)]
    pub front: Side,
    /// The masses, at most [`MASSES`].
    pub masses: Vec<Mass>,
    /// A raised deck over open water: the masses need not reach the ground or the box's sides,
    /// since the island draws the water beneath (#2565).
    #[serde(default)]
    pub open_under: bool,
    /// The plan is given in thousandths of the box, not on the 0.05 grid: a design whose
    /// proportions were written to fill its box exactly (#3587).
    #[serde(default)]
    pub fine_plan: bool,
}

impl BuildingParams {
    /// The authored design `wall` with `masses` facing `front`, without a roof colour or windows.
    pub(crate) fn authored(wall: Colour, front: Side, masses: Vec<Mass>) -> Self {
        Self {
            wall,
            roof_colour: None,
            windows: None,
            storeys: 0,
            front,
            masses,
            open_under: false,
            fine_plan: false,
        }
    }

    /// The design with its roof in `roof_colour`.
    #[must_use]
    pub(crate) fn with_roof_colour(mut self, roof_colour: Colour) -> Self {
        self.roof_colour = Some(roof_colour);
        self
    }
}

/// The most masses a row may give.
pub const MASSES: usize = 4;
/// The most masses a kind-based design may hold: its bodies and its features (#2559).
pub const DESIGN_MASSES: usize = 8;
/// The grid a mass's fractions sit on.
const GRID: f32 = 0.05;
/// The most storeys of windows.
const STOREYS: u8 = 12;
/// About how far apart window panes are, in metres.
const PANE_PITCH: f32 = 3.2;
/// Chords round a barrel roof's half circle.
const BARREL_FACETS: usize = 6;

impl Roof {
    /// The roof's share of a mass's height when a row gives none.
    const fn pitch(self) -> f32 {
        match self {
            Self::Flat => 0.0,
            Self::Gable | Self::Hip | Self::Barrel => 0.35,
            Self::Shed => 0.25,
            Self::Cone => 0.5,
        }
    }
}

/// Adds the model of `p` at `site` to `m`.
pub(crate) fn build(p: &BuildingParams, site: &Site, m: &mut Model) {
    let mut own = building(p, site);
    // A blue roof or awning is paint, not water.
    own.ground(GroundKind::Plain, blue_paint);
    m.push(own);
}

/// Whether `colour` is a blue paint: its blue above its red and at least 1.5 times it. That takes
/// `BLUE`, `DARK_BLUE` and their darker shades, and leaves the bluish greys `ROCK`, `ROAD` and
/// `ASPHALT`.
fn blue_paint([r, _, b]: [u8; 3]) -> bool {
    b > r && 2 * u16::from(b) >= 3 * u16::from(r)
}

/// The model of `p` at `site`, at the most detail its budget pays.
fn building(p: &BuildingParams, site: &Site) -> Model {
    // Windows: panes, then strips, then none; lettering is dropped last.
    let levels = [
        BuildingDetail {
            panes: true,
            windows: true,
            text: true,
            crenel: true,
        },
        BuildingDetail {
            panes: false,
            windows: true,
            text: true,
            crenel: true,
        },
        BuildingDetail {
            panes: false,
            windows: false,
            text: true,
            crenel: true,
        },
        BuildingDetail {
            panes: false,
            windows: false,
            text: false,
            crenel: false,
        },
    ];
    let mut chosen = levels[levels.len() - 1];
    let mut fits = false;
    for d in levels {
        if cost(p, site, d) <= site.budget {
            chosen = d;
            fits = true;
            break;
        }
    }
    if !fits {
        // Even the barest detailed level costs more than the budget: a flat-roofed box is
        // the fewest triangles a building draws recognisably.
        let fallback = taper_box([0.0; 4], false);
        if fallback.tris() <= site.budget
            && let Ok(bounds) = site.box3()
        {
            let solid = fallback.fit(bounds.min(), bounds.max());
            let windowed = p.windows.is_some() || p.masses.iter().any(|m| m.windows.is_some());
            let look = if windowed {
                Look::Windows(WindowMode::Grid)
            } else {
                Look::Flat
            };
            let mut own = Model::new();
            own.add(solid, p.wall, look);
            return own;
        }
        return Model::new();
    }
    design(p, site, chosen)
}

/// How much detail a building draws.
#[derive(Clone, Copy, Debug)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "one switch per kind of detail"
)]
struct BuildingDetail {
    panes: bool,
    windows: bool,
    text: bool,
    crenel: bool,
}

/// The triangles `p` draws at `d`.
fn cost(p: &BuildingParams, site: &Site, d: BuildingDetail) -> u32 {
    design(p, site, d).tris()
}

/// The model of `p` at `site` with detail `d`, in metres.
fn design(p: &BuildingParams, site: &Site, d: BuildingDetail) -> Model {
    let Ok(bounds) = site.box3() else {
        return Model::new();
    };
    let [w, h, l] = bounds.size();
    let mut out = Model::new();
    for (mass, hair) in p.masses.iter().zip(hairs(&p.masses, [w, h, l])) {
        if mass.open_ground {
            let alone = BuildingParams {
                masses: vec![Mass {
                    open_ground: false,
                    blank: true,
                    ..mass.clone()
                }],
                ..p.clone()
            };
            let mut ground = design(&alone, site, d);
            ground
                .ground(GroundKind::Tarmac, |_| true)
                .ground(GroundKind::Grass, |c| c == swatch::GREEN.0)
                .ground_swatches();
            out.push(ground);
            continue;
        }
        let wall = mass.wall.unwrap_or(p.wall);
        let roof_colour = mass
            .roof_colour
            .or(p.roof_colour)
            .unwrap_or_else(|| wall.darker(0.3));
        let [fx0, fz0, fx1, fz1] = mass.rect;
        let mut rect = bounds
            .slice_fraction(Axis::X, fx0..fx1)
            .slice_fraction(Axis::Z, fz0..fz1)
            .rect_xz();
        let [west, south, east, north] = hair;
        rect = [
            rect[0] + west,
            rect[1] + south,
            rect[2] - east,
            rect[3] - north,
        ];
        // The mass validator allows a small tolerance above normalized height 1.0.
        let (mut y0, mut top) = (mass.y0 * h, (mass.y0 + mass.h) * h);
        // Battlements stand inside the mass's height, on a flat roof; a mass standing on one
        // starts at the lowered roof.
        let merlon_h = merlon_height(mass, h, d);
        for under in p.masses.iter().filter(|u| !std::ptr::eq(*u, mass)) {
            let [ux0, uz0, ux1, uz1] = under.rect;
            let overlaps = ux0 < fx1 && fx0 < ux1 && uz0 < fz1 && fz0 < uz1;
            if overlaps && mass.y0 > 0.0 && (under.y0 + under.h - mass.y0).abs() < 1e-3 {
                y0 -= merlon_height(under, h, d);
            }
        }
        if let Some(trim) = mass.trim {
            if let Ok(bounds) = Box3::try_new([rect[0], y0, rect[1]], [rect[2], top, rect[3]]) {
                let placed = trim::Placed {
                    bounds,
                    front: p.front,
                    wall,
                    roof: roof_colour,
                };
                trim::lay(&mut out, trim, &placed, d.text);
            }
            continue;
        }
        let merlon_top = top;
        top -= merlon_h;
        let pitch = mass
            .pitch
            .unwrap_or_else(|| mass.roof.pitch())
            .clamp(0.0, 0.95);
        let eave = top - pitch * (top - y0);
        // An awning stands its wall back by its depth; the awning fills the gap.
        let mut hung: Option<(FaceFrame, &Awning)> = None;
        if let Some(a) = &mass.awning {
            let deep = match p.front {
                Side::N | Side::S => rect[3] - rect[1],
                Side::E | Side::W => rect[2] - rect[0],
            } * a.depth.clamp(0.0, 0.5);
            match p.front {
                Side::N => rect[3] -= deep,
                Side::S => rect[1] += deep,
                Side::E => rect[2] -= deep,
                Side::W => rect[0] += deep,
            }
            let ring = footprint(mass.plan, rect);
            let faces = walls(&ring, y0, eave);
            if let Some(k) = facing(&faces, p.front) {
                hung = Some((faces[k], a));
            }
        }
        let ring = footprint(mass.plan, rect);
        let faces = walls(&ring, y0, eave);
        let front = facing(&faces, p.front);
        let storeys = mass.storeys.unwrap_or(p.storeys);
        let win = mass.windows.or(p.windows);
        let storeys = if win.is_some() && storeys == 0 {
            1
        } else {
            storeys
        }
        .min(STOREYS);
        for (k, face) in faces.iter().enumerate() {
            let [fw, fh] = face.size();
            let mut patches: Vec<Patch> = Vec::new();
            // What the modern look draws on the wall itself: nothing, unless it has a window
            // colour (below).
            let mut glazing = WindowMode::None;
            if let Some(bands_) = &mass.bands {
                patches.extend(wall_bands(bands_));
            } else if let (Some(_), false, false) = (win, d.windows, mass.blank) {
                // Its windows did not fit the budget: the modern look's grid stands in.
                glazing = WindowMode::Grid;
            } else if let (Some(ink), true) = (win, d.windows && !mass.blank) {
                let panes = if d.panes {
                    // Nudged up past a tie in the rounding, so a stand-back cannot drop a pane.
                    ((fw + 2.0 * hair.iter().sum::<f32>()) / PANE_PITCH)
                        .round()
                        .clamp(1.0, 10.0)
                } else {
                    0.0
                };
                #[expect(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "1..=10"
                )]
                let panes = panes as u8;
                let margin = (0.6 / fw.max(1e-6)).min(0.08);
                patches.extend(
                    windows(ink, storeys, panes, margin)
                        .into_iter()
                        .map(|p| p.with_window(WindowMode::Glass)),
                );
            }
            let front_or_back = front.is_some_and(|f| k == f || k == (f + 2) % faces.len());
            if let (Some(ink), true, true) = (win, d.windows, front_or_back) {
                patches.extend(
                    mass.openings
                        .iter()
                        .map(|at| Patch::new(*at, ink).with_window(WindowMode::Glass)),
                );
            }
            if glazing != WindowMode::None {
                let whole = Patch::new([0.0, 0.0, 1.0, 1.0], wall).with_window(glazing);
                patches.insert(0, whole);
            }
            let mut extra = Model::new();
            if Some(k) == front {
                if let Some(ink) = mass.door {
                    patches.push(door([fw, fh], mass.door_at, ink));
                }
                if let Some(e) = mass.emblem {
                    let (holes, solids) = emblem(face, e.shape, e.colour, wall, e.at, e.size * fh);
                    patches.extend(holes);
                    extra.push(solids);
                }
                if let Some(sign) = mass.sign {
                    let at = mass.sign_at.unwrap_or(SIGN);
                    patches.push(Patch::new(at, sign));
                    if let (Some(text), true) = (&mass.text, d.text) {
                        let ink = mass.ink.unwrap_or_else(|| sign.contrast());
                        patches.extend(letters(text, ink, at, [fw, fh]));
                    }
                    if let (Some(sym), true) = (mass.symbol, d.text) {
                        let ink = mass.ink.unwrap_or_else(|| sign.contrast());
                        let ratio = (at[2] - at[0]) * fw / ((at[3] - at[1]) * fh).max(1e-6);
                        #[expect(
                            clippy::cast_possible_truncation,
                            clippy::cast_sign_loss,
                            reason = "1..=3"
                        )]
                        let count = (ratio / 2.5).round().clamp(1.0, 3.0) as u8;
                        patches.extend(symbols(sym, count, ink, at, [fw, fh]));
                    }
                }
            }
            let mut painted = paint(face, wall, &patches);
            painted.push(extra);
            out.push(painted);
        }
        if let Some((face, a)) = hung {
            let [_, fh] = face.size();
            let deep = match p.front {
                Side::N | Side::S => (mass.rect[3] - mass.rect[1]) * l,
                Side::E | Side::W => (mass.rect[2] - mass.rect[0]) * w,
            } * a.depth.clamp(0.0, 0.5);
            out.push(awning(
                &face,
                [0.0, 1.0],
                a.at,
                deep,
                (deep * 0.4).min(fh * a.at),
                &a.colours,
                a.stripes,
            ));
        }
        if y0 > 0.0 && !mass.on_slab {
            let ring3: Vec<[f32; 3]> = ring.iter().map(|q| [q[0], y0, q[1]]).collect();
            out.add(fan(&ring3, [0.0, -1.0, 0.0]), wall.darker(0.2), Look::Flat);
        }
        let along_x = match mass.ridge {
            Some(Axis::X) => true,
            Some(Axis::Z) => false,
            _ => rect[2] - rect[0] >= rect[3] - rect[1],
        };
        let low = mass.low.unwrap_or(p.front);
        if let Ok(roof_bounds) = Box3::try_new([rect[0], eave, rect[1]], [rect[2], top, rect[3]]) {
            let built = roof(
                roof_bounds,
                mass.roof,
                mass.plan,
                along_x,
                low,
                roof_colour,
                wall,
                BARREL_FACETS,
            );
            out.push(built.model);
            if let Some(face) = built.top {
                let patches = mass.roof_bands.as_ref().map_or_else(Vec::new, roof_bands);
                out.push(paint(&face, roof_colour, &patches));
            }
        }
        if merlon_h > 0.0 {
            for s in merlons(rect, top, merlon_top) {
                out.add(s, wall.darker(0.1), Look::Flat);
            }
        }
    }
    out
}

/// How far one wall stands back from another it would share a plane with, in metres.
const HAIR: f32 = 1e-3;

/// How far to draw each mass's `[x0, z0, x1, z1]` sides inside its rectangle, in a box of
/// `size`, so no two masses have walls in one place: of two that would, the one with a door,
/// sign, emblem or awning keeps the plane, else the later one.
/// A mass on battlements also stands in on every side.
fn hairs(masses: &[Mass], [w, h, l]: [f32; 3]) -> Vec<[f32; 4]> {
    let scale = [w, l, w, l];
    let meet =
        |a0: f32, a1: f32, b0: f32, b1: f32, size: f32| (a1.min(b1) - a0.max(b0)) * size > HAIR;
    let fronted =
        |m: &Mass| m.door.is_some() || m.sign.is_some() || m.emblem.is_some() || m.awning.is_some();
    // Those that keep their planes first.
    let mut order: Vec<(usize, &Mass)> = masses.iter().enumerate().rev().collect();
    order.sort_by_key(|(_, m)| !fronted(m));
    let mut out = vec![[0.0; 4]; masses.len()];
    let mut placed: Vec<(&Mass, [f32; 4])> = Vec::new();
    for (i, a) in order.into_iter().filter(|(_, m)| !m.open_ground) {
        // A mass on battlements stands inside them all round: a merlon may end where it does.
        let merloned = masses
            .iter()
            .any(|b| b.crenel && ((b.y0 + b.h - a.y0) * h).abs() < HAIR);
        let mut hair = [if merloned { HAIR } else { 0.0 }; 4];
        for (side, inset) in hair.iter_mut().enumerate() {
            let across = 1 - side % 2;
            for (b, held) in &placed {
                if ((a.rect[side] - b.rect[side]) * scale[side]).abs() < HAIR
                    && meet(
                        a.rect[across],
                        a.rect[across + 2],
                        b.rect[across],
                        b.rect[across + 2],
                        scale[across],
                    )
                    && meet(a.y0, a.y0 + a.h, b.y0, b.y0 + b.h, h)
                {
                    *inset = f32::max(*inset, held[side] + HAIR);
                }
            }
        }
        placed.push((a, hair));
        if let Some(slot) = out.get_mut(i) {
            *slot = hair;
        }
    }
    out
}

/// The height of `mass`'s battlements in metres in a box `h` tall; 0 for a mass without any.
fn merlon_height(mass: &Mass, h: f32, d: BuildingDetail) -> f32 {
    if mass.crenel && d.crenel && mass.roof == Roof::Flat {
        (mass.h * h * 0.12).clamp(0.4, 1.0)
    } else {
        0.0
    }
}

/// Battlements round the edge of `rect` (`[x0, z0, x1, z1]` in metres) from `y0` to `y1`: a few
/// merlons along each side, a gap as wide between them.
fn merlons(rect: [f32; 4], y0: f32, y1: f32) -> Vec<Solid> {
    let [x0, z0, x1, z1] = rect;
    let thick = ((x1 - x0).min(z1 - z0) * 0.08).clamp(0.3, 0.8);
    let mut out = Vec::new();
    let mut along = |lo: [f32; 2], hi: [f32; 2], x_axis: bool| {
        let len = if x_axis { hi[0] - lo[0] } else { hi[1] - lo[1] };
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "3..=7"
        )]
        let n = ((len / 3.0).round().clamp(3.0, 7.0)) as u32;
        #[expect(clippy::cast_precision_loss, reason = "at most 7")]
        let step = len / (2 * n - 1) as f32;
        for k in 0..n {
            #[expect(clippy::cast_precision_loss, reason = "at most 7")]
            let a = 2.0 * k as f32 * step;
            let (a0, a1) = (a, a + step);
            let (lo3, hi3) = if x_axis {
                ([lo[0] + a0, y0, lo[1]], [lo[0] + a1, y1, lo[1] + thick])
            } else {
                ([lo[0], y0, lo[1] + a0], [lo[0] + thick, y1, lo[1] + a1])
            };
            out.push(taper_box([0.0; 4], false).fit(lo3, hi3));
        }
    };
    along([x0, z0], [x1, z0], true);
    along([x0, z1 - thick], [x1, z1], true);
    along([x0, z0], [x0, z1], false);
    along([x1 - thick, z0], [x1, z1], false);
    out
}

/// The patches of `b` on an upright wall.
fn wall_bands(b: &Bands) -> Vec<Patch> {
    let rows = if b.rows == 0 { b.n } else { b.rows };
    if b.check {
        checks(&b.colours, b.n, rows)
    } else {
        // `y` bands stack up the wall; `x` or `z` stripes stand along it.
        stripes(&b.colours, b.n, b.across == Axis::Y)
    }
}

/// The patches of `b` on a flat roof, whose `s` runs along `z` and `t` along `x`: a chequer
/// has `n` columns across `x` and `rows` along `z`.
fn roof_bands(b: &Bands) -> Vec<Patch> {
    let rows = if b.rows == 0 { b.n } else { b.rows };
    if b.check {
        checks(&b.colours, rows, b.n)
    } else {
        stripes(&b.colours, b.n, b.across == Axis::X)
    }
}

/// The grid of a design with a [`BuildingParams::fine_plan`].
const FINE_GRID: f32 = 0.001;

/// Whether `v` sits on the grid of `step`.
fn on_grid(v: f32, step: f32) -> bool {
    ((v / step).round() * step - v).abs() < 1e-4
}

/// Why a masses design cannot be built.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MassesError {
    /// The design has no masses, or more than the recipe allows.
    MassCount {
        /// How many masses it has.
        count: usize,
        /// The most it may have.
        most: usize,
    },
    /// A mass's coordinate is off the design grid.
    OffGrid {
        /// The mass's index.
        mass: usize,
        /// The off-grid coordinate.
        value: f32,
    },
    /// A mass's box is not inside `0..1` with `x0 < x1` and `z0 < z1`.
    BoxOutside {
        /// The mass's index.
        mass: usize,
        /// Its `[x0, z0, x1, z1]` box.
        rect: [f32; 4],
    },
    /// A mass's `y0` and `h` leave the box.
    HeightRange {
        /// The mass's index.
        mass: usize,
        /// Where it starts above the floor.
        y0: f32,
        /// Its height.
        h: f32,
    },
    /// A mass's roof does not fit its plan.
    RoofPlan {
        /// The mass's index.
        mass: usize,
        /// Its roof.
        roof: Roof,
        /// Its plan.
        plan: Plan,
    },
    /// A mass's pitch is outside `0..0.95`.
    PitchOutOfRange {
        /// The mass's index.
        mass: usize,
    },
    /// A mass has more storeys than the design counts.
    TooManyStoreys {
        /// The mass's index.
        mass: usize,
    },
    /// A mass's bands need colours and `n` above 0.
    Bands {
        /// The mass's index.
        mass: usize,
    },
    /// A mass's awning needs colours, depth `0..0.5` and `at` `0..1`.
    Awning {
        /// The mass's index.
        mass: usize,
    },
    /// A mass's `door_at` is not `0 <= s0 < s1 <= 1` with `0 < t1 <= 1`.
    DoorRange {
        /// The mass's index.
        mass: usize,
    },
    /// A mass's text or symbol needs a sign.
    Sign {
        /// The mass's index.
        mass: usize,
    },
    /// The masses do not reach every side of the box.
    Reach,
}

impl std::fmt::Display for MassesError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MassCount { count, most } => write!(f, "{count} masses; give 1 to {most}"),
            Self::OffGrid { mass, value } => {
                write!(f, "mass {mass}: {value} is off the plan grid")
            }
            Self::BoxOutside { mass, rect } => write!(
                f,
                "mass {mass}: box {rect:?} is not inside 0..1 with x0 < x1 and z0 < z1"
            ),
            Self::HeightRange { mass, y0, h } => {
                write!(f, "mass {mass}: y0 {y0} and h {h} leave the box")
            }
            Self::RoofPlan { mass, roof, plan } => {
                write!(
                    f,
                    "mass {mass}: a {roof:?} roof does not fit a {plan:?} plan"
                )
            }
            Self::PitchOutOfRange { mass } => write!(f, "mass {mass}: pitch outside 0..0.95"),
            Self::TooManyStoreys { mass } => {
                write!(f, "mass {mass}: more than {STOREYS} storeys")
            }
            Self::Bands { mass } => write!(f, "mass {mass}: bands need colours and n above 0"),
            Self::Awning { mass } => write!(
                f,
                "mass {mass}: an awning needs colours, depth 0..0.5 and at 0..1"
            ),
            Self::DoorRange { mass } => write!(
                f,
                "mass {mass}: door_at needs 0 <= s0 < s1 <= 1 and 0 < t1 <= 1"
            ),
            Self::Sign { mass } => write!(f, "mass {mass}: text or a symbol needs a sign"),
            Self::Reach => write!(
                f,
                "the masses must reach every side of the box: 0..1 across, along and up"
            ),
        }
    }
}

impl std::error::Error for MassesError {}

/// The checks a design cannot make, with at most `most` masses.
pub(crate) fn check_up_to(p: &BuildingParams, most: usize) -> Result<(), MassesError> {
    if p.masses.is_empty() || p.masses.len() > most {
        return Err(MassesError::MassCount {
            count: p.masses.len(),
            most,
        });
    }
    let (mut lo, mut hi, mut top, mut floor) = ([1.0f32; 2], [0.0f32; 2], 0.0f32, 1.0f32);
    for (k, m) in p.masses.iter().enumerate() {
        let [x0, z0, x1, z1] = m.rect;
        let all = [x0, z0, x1, z1, m.h, m.y0];
        let step = if p.fine_plan { FINE_GRID } else { GRID };
        if let Some(v) = all.iter().find(|v| !on_grid(**v, step)) {
            return Err(MassesError::OffGrid { mass: k, value: *v });
        }
        if !(0.0..=1.0).contains(&x0)
            || !(0.0..=1.0).contains(&z1)
            || x0 >= x1
            || z0 >= z1
            || x1 > 1.0
            || z0 < 0.0
        {
            return Err(MassesError::BoxOutside {
                mass: k,
                rect: m.rect,
            });
        }
        if m.h <= 0.0 || m.y0 < 0.0 || m.y0 + m.h > 1.0 + 1e-4 {
            return Err(MassesError::HeightRange {
                mass: k,
                y0: m.y0,
                h: m.h,
            });
        }
        if !m.roof.fits(m.plan) {
            return Err(MassesError::RoofPlan {
                mass: k,
                roof: m.roof,
                plan: m.plan,
            });
        }
        if m.pitch.is_some_and(|v| !(0.0..=0.95).contains(&v)) {
            return Err(MassesError::PitchOutOfRange { mass: k });
        }
        if m.storeys.unwrap_or(p.storeys) > STOREYS {
            return Err(MassesError::TooManyStoreys { mass: k });
        }
        for b in [&m.bands, &m.roof_bands].into_iter().flatten() {
            if b.colours.is_empty() || b.n == 0 {
                return Err(MassesError::Bands { mass: k });
            }
        }
        if let Some(a) = &m.awning
            && (a.colours.is_empty()
                || !(0.0..=0.5).contains(&a.depth)
                || !(0.0..=1.0).contains(&a.at))
        {
            return Err(MassesError::Awning { mass: k });
        }
        if m.door_at.is_some_and(|[s0, s1, t1]| {
            !(0.0 <= s0 && s0 < s1 && s1 <= 1.0 && 0.0 < t1 && t1 <= 1.0)
        }) {
            return Err(MassesError::DoorRange { mass: k });
        }
        if (m.text.is_some() || m.symbol.is_some()) && m.sign.is_none() {
            return Err(MassesError::Sign { mass: k });
        }
        lo = [lo[0].min(x0), lo[1].min(z0)];
        hi = [hi[0].max(x1), hi[1].max(z1)];
        top = top.max(m.y0 + m.h);
        floor = floor.min(m.y0);
    }
    let spans = lo.iter().all(|v| v.abs() < 1e-4) && hi.iter().all(|v| (v - 1.0).abs() < 1e-4);
    if (!p.open_under && (!spans || floor.abs() > 1e-4)) || (top - 1.0).abs() > 1e-4 {
        return Err(MassesError::Reach);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{CheckOpts, RecipeSpec, check_harness, recipe_case, toml_row};
    use stunt_core::world::OpenModelMesh;

    fn parse_row(text: &str) -> Result<BuildingParams, RecipeError> {
        let p: BuildingParams = toml_row(text)
            .try_into()
            .map_err(|e: toml::de::Error| RecipeError::invalid(e.to_string()))?;
        check_up_to(&p, MASSES).map_err(RecipeError::from)?;
        Ok(p)
    }

    const ROWS: [&str; 4] = [
        r##"{ wall = "#8a5c3c", windows = "#3c3c4c", storeys = 2, masses = [ { box = [0, 0, 1, 1], h = 1, door = "#4c3024", sign = "#c8a048", text = "SALOON", awning = { colours = ["#7c3c2c", "#d8d0c0"] } } ] }"##,
        r##"{ wall = "#a8b898", masses = [ { box = [0, 0, 0.65, 1], h = 1, roof = "gable" }, { box = [0.65, 0.2, 1, 0.8], h = 0.7, roof = "shed", wall = "#9c8494" } ] }"##,
        r##"{ wall = "#7c7c4c", masses = [ { plan = "octagon", box = [0, 0, 1, 1], h = 1, roof = "cone", roof_colour = "#5c643c" } ] }"##,
        r##"{ wall = "#d8d8d0", windows = "#405060", storeys = 3, masses = [ { box = [0, 0, 1, 1], h = 1, roof = "barrel", emblem = { shape = "cross", colour = "#c03030", at = [0.5, 0.8], size = 0.2 } }, { box = [0.1, 0, 0.3, 0.2], h = 0.3, roof = "hip", roof_bands = { colours = ["#c03030", "#f0f0f0"], n = 4, check = true } } ] }"##,
    ];

    /// The triangles of `mesh` asking for no windows, a grid and a pane.
    fn windows_of(mesh: &OpenModelMesh) -> [usize; 3] {
        let modes: Vec<WindowMode> = mesh.materials.slots().map(|m| m.window).collect();
        let mut n = [0; 3];
        for i in 0..mesh.triangles.len() {
            n[match modes[usize::from(mesh.material_slot(i))] {
                WindowMode::None => 0,
                WindowMode::Grid => 1,
                WindowMode::Glass => 2,
            }] += 1;
        }
        n
    }

    #[test]
    fn painted_windows_are_panes_and_a_wall_that_lost_them_takes_the_grid() {
        let site = Site {
            size: [10.0; 3],
            seed: 0,
            budget: 2000,
        };
        let drawn = |p: &BuildingParams, windows| {
            let d = BuildingDetail {
                panes: windows,
                windows,
                text: false,
                crenel: false,
            };
            windows_of(&design(p, &site, d).finish_with(site.size, FitMode::Exact))
        };
        let p = parse_row(
            r##"{ wall = "#8a5c3c", windows = "#3c3c4c", storeys = 2, masses = [ { box = [0, 0, 1, 1], h = 1 } ] }"##,
        )
        .unwrap();
        let [_, grid, glass] = drawn(&p, true);
        assert!(glass > 0 && grid == 0, "{glass} pane, {grid} grid");
        let [bare, grid, glass] = drawn(&p, false);
        assert_eq!([grid, glass], [8, 0], "four walls, {bare} others bare");
        // A wall painted in its window colour is all glass.
        let curtain = parse_row(
            r##"{ wall = "#3c3c4c", windows = "#3c3c4c", masses = [ { box = [0, 0, 1, 1], h = 1 } ] }"##,
        )
        .unwrap();
        let [_, grid, glass] = drawn(&curtain, true);
        assert_eq!([grid, glass], [0, 8]);
        // A row with no window colour asks for none.
        let plain =
            parse_row(r##"{ wall = "#8a5c3c", masses = [ { box = [0, 0, 1, 1], h = 1 } ] }"##)
                .unwrap();
        for windows in [true, false] {
            let [_, grid, glass] = drawn(&plain, windows);
            assert_eq!([grid, glass], [0, 0]);
        }
        // The box a building too poor for any detail falls back to keeps the grid on its sides,
        // whether the row or a mass names the window colour. Two masses cost more than it does.
        let rows = [
            r##"{ wall = "#8a5c3c", windows = "#3c3c4c", masses = [ { box = [0, 0, 0.5, 1], h = 1 }, { box = [0.5, 0, 1, 1], h = 0.5 } ] }"##,
            r##"{ wall = "#8a5c3c", masses = [ { box = [0, 0, 0.5, 1], h = 1, windows = "#3c3c4c" }, { box = [0.5, 0, 1, 1], h = 0.5 } ] }"##,
        ];
        for text in rows {
            let p = parse_row(text).unwrap();
            let mut model = Model::new();
            build(&p, &Site { budget: 12, ..site }, &mut model);
            let fallback = model.finish_with(site.size, FitMode::Exact);
            assert_eq!(fallback.triangles.len(), 10, "one box, no bottom");
            assert_eq!(windows_of(&fallback), [2, 8, 0]);
        }
    }

    /// A mass standing on a crenellated one starts at its lowered roof, so nothing floats.
    #[test]
    fn a_mass_on_battlements_stands_on_the_lowered_roof() {
        let p: BuildingParams = toml_row(
            r##"{ wall = "#808080", masses = [ { box = [0, 0, 1, 1], h = 0.5, crenel = true }, { box = [0.4, 0.4, 0.6, 0.6], y0 = 0.5, h = 0.5 } ] }"##,
        )
        .try_into()
        .unwrap();
        let site = Site {
            size: [10.0, 10.0, 10.0],
            seed: 0,
            budget: 2000,
        };
        let d = BuildingDetail {
            panes: false,
            windows: false,
            text: false,
            crenel: true,
        };
        // The base is 5 m tall and its battlements 0.6 m, so its roof is at 4.4 m.
        let mesh = design(&p, &site, d).finish_with([10.0, 10.0, 10.0], FitMode::Exact);
        let low = mesh
            .triangles
            .iter()
            .flat_map(|(corners, _)| corners.iter())
            .filter(|p| p[1] > 1.0 && p[0].abs() < 1.1 && p[2].abs() < 1.1)
            .map(|p| p[1])
            .fold(f32::MAX, f32::min);
        assert!((low - 4.4).abs() < 1e-3, "the tower starts at {low}");
    }

    #[test]
    fn an_accepted_mass_top_keeps_its_height() {
        let p: BuildingParams =
            toml_row(r##"{ wall = "#808080", masses = [ { box = [0, 0, 1, 1], h = 1.00005 } ] }"##)
                .try_into()
                .unwrap();
        check_up_to(&p, MASSES).expect("the height is within the accepted tolerance");
        let site = Site {
            size: [10.0; 3],
            seed: 0,
            budget: 2000,
        };
        let detail = BuildingDetail {
            panes: false,
            windows: false,
            text: false,
            crenel: false,
        };
        let model = design(&p, &site, detail);
        let top = model.bounds().expect("the mass has geometry").max()[1];
        assert_eq!(top.to_bits(), (p.masses[0].h * site.size[1]).to_bits());
        assert!(top > site.size[1]);
    }

    /// A blank mass draws no windows; without the mark a storeys of 0 still draws one storey.
    #[test]
    fn a_blank_mass_draws_no_windows() {
        let site = Site {
            size: [10.0; 3],
            seed: 0,
            budget: 2000,
        };
        let detail = BuildingDetail {
            panes: true,
            windows: true,
            text: true,
            crenel: true,
        };
        let mut p: BuildingParams = toml::Value::try_into(toml_row(
            r##"{ wall = "#808080", windows = "#102030", storeys = 2, masses = [ { box = [0, 0, 1, 1], h = 1, storeys = 0 } ] }"##,
        ))
        .unwrap();
        let ink = p.windows.expect("the row gives a window colour");
        let draws_windows = |p: &BuildingParams| {
            let mesh = design(p, &site, detail).finish_with(site.size, FitMode::Exact);
            mesh.corner_colours.iter().any(|c| c.contains(&ink.0))
        };
        assert!(draws_windows(&p), "0 storeys still draws one");
        for mass in &mut p.masses {
            mass.blank = true;
        }
        assert!(!draws_windows(&p), "a blank mass draws none");
        for mass in &mut p.masses {
            mass.blank = false;
            mass.open_ground = true;
        }
        assert!(!draws_windows(&p), "nor does open ground");
    }

    #[test]
    fn rows_fill_their_box_within_budget() {
        let cases = [
            recipe_case("saloon", ROWS[0]),
            recipe_case("gable-and-shed", ROWS[1]),
            recipe_case("octagon-cone", ROWS[2]),
            recipe_case("barrel-and-emblem", ROWS[3]),
        ];
        let parse = |value: toml::Value| -> Result<BuildingParams, RecipeError> {
            let p: BuildingParams =
                value
                    .try_into()
                    .map_err(|e: toml::de::Error| RecipeError::InvalidParams {
                        recipe: "masses".to_owned(),
                        reason: e.to_string(),
                    })?;
            check_up_to(&p, MASSES).map_err(|e| RecipeError::from(e).named("masses"))?;
            Ok(p)
        };
        check_harness(
            RecipeSpec {
                name: "masses",
                fit: FitMode::Stretch,
                floor: FLOOR,
            },
            &cases,
            &[(20, 1), (44, 1), (100, 1), (100, 2000), (200, 1), (2500, 1)],
            CheckOpts {
                fit: FitMode::Stretch,
                closed_solids: false,
                allow_empty: false,
            },
            build,
            |value| parse(value).map(|_| ()),
            |value, site| {
                let p = parse(value)?;
                let mut m = Model::new();
                build(&p, site, &mut m);
                Ok(m.finish_with(site.size, FitMode::Stretch))
            },
        );
    }

    /// Build cost per triangle, without and with [`Model::finish`]:
    /// `cargo test -p stunt-gen --release -- --ignored --nocapture building_ns_per_tri`.
    #[test]
    #[ignore = "a timing, not a check"]
    #[expect(
        clippy::disallowed_methods,
        clippy::disallowed_types,
        reason = "a timing run reads the clock; the crate's models never do"
    )]
    fn building_ns_per_tri() {
        use crate::model::Model;
        for (i, text) in ROWS.iter().enumerate() {
            let p: BuildingParams = toml::Value::try_into(toml_row(text)).unwrap();
            for budget in [200, 440, 2000] {
                let site = Site {
                    size: [12.0, 7.0, 9.0],
                    seed: 7,
                    budget,
                };
                let rounds = 2000;
                let (mut tris, mut placed, mut finished) = (0, 0.0, 0.0);
                for _ in 0..rounds {
                    let t = std::time::Instant::now();
                    let mut m = Model::new();
                    build(&p, &site, &mut m);
                    placed += t.elapsed().as_secs_f64();
                    tris = m.tris();
                    let mesh = std::hint::black_box(m.finish(site.size));
                    finished += t.elapsed().as_secs_f64();
                    assert!(!mesh.triangles.is_empty(), "built");
                }
                let per = |secs: f64| secs * 1e9 / f64::from(rounds) / f64::from(tris);
                println!(
                    "row {i} budget {budget:>4}: {tris:>4} tris, {:>5.0} ns/tri placed, {:>5.0} ns/tri with normals",
                    per(placed),
                    per(finished)
                );
            }
        }
    }

    #[test]
    fn walls_in_one_place_are_drawn_a_hair_apart() {
        let at = |rect: [f32; 4]| Mass {
            rect,
            h: 1.0,
            ..Mass::default()
        };
        // Two houses that overlap by a tenth, sharing their front and back, and one apart.
        let masses = [
            at([0.0, 0.0, 0.4, 1.0]),
            at([0.3, 0.0, 0.7, 1.0]),
            at([0.8, 0.0, 1.0, 1.0]),
        ];
        let held = hairs(&masses, [10.0, 3.0, 8.0]);
        assert_eq!(held, [[0.0, HAIR, 0.0, HAIR], [0.0; 4], [0.0; 4]]);
        // A door keeps its wall.
        let mut masses = masses;
        masses[0].door = Some(swatch::GLASS);
        let held = hairs(&masses, [10.0, 3.0, 8.0]);
        assert_eq!(held, [[0.0; 4], [0.0, HAIR, 0.0, HAIR], [0.0; 4]]);
    }

    #[test]
    fn a_tight_budget_drops_panes_first() {
        let p: BuildingParams = toml::Value::try_into(toml_row(ROWS[0])).unwrap();
        let site = Site {
            size: [30.0, 9.0, 12.0],
            seed: 1,
            budget: 2000,
        };
        let full = cost(
            &p,
            &site,
            BuildingDetail {
                panes: true,
                windows: true,
                text: true,
                crenel: true,
            },
        );
        let strips = cost(
            &p,
            &site,
            BuildingDetail {
                panes: false,
                windows: true,
                text: true,
                crenel: true,
            },
        );
        let bare = cost(
            &p,
            &site,
            BuildingDetail {
                panes: false,
                windows: false,
                text: false,
                crenel: false,
            },
        );
        assert!(full > strips && strips > bare, "{full} {strips} {bare}");
    }

    #[test]
    fn bad_rows_are_refused() {
        for bad in [
            r##"{ wall = "#808080", masses = [] }"##,
            r##"{ wall = "#808080", masses = [ { box = [0, 0, 0.93, 1], h = 1 } ] }"##,
            r##"{ wall = "#808080", masses = [ { box = [0, 0, 0.9, 1], h = 1 } ] }"##,
            r##"{ wall = "#808080", masses = [ { box = [0, 0, 1, 1], h = 0.8 } ] }"##,
            r##"{ wall = "#808080", masses = [ { box = [0, 0, 1, 1], h = 1, plan = "octagon", roof = "gable" } ] }"##,
            r##"{ wall = "#808080", masses = [ { box = [0, 0, 1, 1], h = 1, text = "HI" } ] }"##,
            r##"{ wall = "#808080", masses = [ { box = [0, 0, 1, 1], h = 1, porch = true } ] }"##,
            r##"{ wall = "#808080", masses = [ { box = [0, 0, 1, 1], h = 1 }, { box = [0, 0, 1, 1], h = 1 }, { box = [0, 0, 1, 1], h = 1 }, { box = [0, 0, 1, 1], h = 1 }, { box = [0, 0, 1, 1], h = 1 } ] }"##,
        ] {
            assert!(parse_row(bad).is_err(), "{bad}");
        }
        for good in ROWS {
            parse_row(good).unwrap();
        }
    }
}
