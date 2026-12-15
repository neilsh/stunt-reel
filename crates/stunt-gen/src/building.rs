//! Block buildings (#2519): up to four box masses with roofs, painted walls and a dressed front.
//!
//! Each mass is a rectangle or octagon on the floor plan with its own roof (flat, gable, hip, shed, cone or barrel), walls painted with window
//! strips or stripes, and on the front a door, a sign with lettering, an emblem or an awning.
//!
//! A row gives the masses' plan rectangles and heights as box fractions on a 0.05 grid, read by
//! eye; together they span the box, so the model fills it without stretching. Windows are paint
//! on the wall faces, never geometry, and the budget decides between panes, strips and none.

#![expect(
    clippy::indexing_slicing,
    reason = "x, y and z of a `[f32; 3]` indexed by an axis in 0..3"
)]

use serde::Deserialize;

use crate::colour::Colour;
use crate::model::{Look, Model};
use crate::parts::bands::{Patch, checks, paint, stripes, windows};
use crate::parts::front::{SIGN, Shape, awning, door, emblem};
use crate::parts::roof::{Roof, roof};
use crate::parts::symbol::{Symbol, symbols};
use crate::parts::text::letters;
use crate::parts::tone::{contrast, darker};
use crate::parts::wall::{Plan, Side, facing, footprint, walls};
use crate::solid::{Solid, facing as fan, taper_box};
pub use crate::space::Axis;
use crate::space::{Box3, FaceFrame};
use crate::template::{Site, Template, hex, hexes, some_hex};

/// The building template.
#[derive(Clone, Copy, Debug)]
pub struct Building;

/// Paint in bands: stripes changing colour along `across`, or a chequer when `check`.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Bands {
    /// The colours, cycled.
    #[serde(deserialize_with = "hexes")]
    pub colours: Vec<[u8; 3]>,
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
    #[serde(deserialize_with = "hex")]
    pub colour: [u8; 3],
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
    #[serde(deserialize_with = "hexes")]
    pub colours: Vec<[u8; 3]>,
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
pub struct Mass {
    /// Its plan rectangle, `[x0, z0, x1, z1]` fractions of the box.
    #[serde(rename = "box")]
    pub rect: [f32; 4],
    /// Its height with its roof, a share of the box's.
    pub h: f32,
    /// Where it starts above the floor, a share of the box's height.
    #[serde(default)]
    pub y0: f32,
    /// A rectangle or an octagon in it.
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
    #[serde(default, deserialize_with = "some_hex")]
    pub wall: Option<[u8; 3]>,
    /// Its roof colour; the row's, else a darker wall, when absent.
    #[serde(default, deserialize_with = "some_hex")]
    pub roof_colour: Option<[u8; 3]>,
    /// Its window colour; the row's when absent.
    #[serde(default, deserialize_with = "some_hex")]
    pub windows: Option<[u8; 3]>,
    /// Its storeys of windows; the row's when absent, 0 for none.
    #[serde(default)]
    pub storeys: Option<u8>,
    /// Paint on its walls in place of windows.
    #[serde(default)]
    pub bands: Option<Bands>,
    /// Paint on a flat roof.
    #[serde(default)]
    pub roof_bands: Option<Bands>,
    /// A door on its front wall, in this colour.
    #[serde(default, deserialize_with = "some_hex")]
    pub door: Option<[u8; 3]>,
    /// The door's `[s0, s1, t1]` on the front wall; a centred door when absent.
    #[serde(default)]
    pub door_at: Option<[f32; 3]>,
    /// A sign on its front wall, in this colour.
    #[serde(default, deserialize_with = "some_hex")]
    pub sign: Option<[u8; 3]>,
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
    #[serde(default, deserialize_with = "some_hex")]
    pub ink: Option<[u8; 3]>,
    /// An emblem on its front wall.
    #[serde(default)]
    pub emblem: Option<Emblem>,
    /// An awning over its front wall.
    #[serde(default)]
    pub awning: Option<Awning>,
    /// Battlements along the top of a flat roof, inside the mass's height (#2565).
    #[serde(default)]
    pub crenel: bool,
}

/// What a building row says.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct BuildingParams {
    /// The wall colour.
    #[serde(deserialize_with = "hex")]
    pub wall: [u8; 3],
    /// The roof colour; a darker wall when absent.
    #[serde(default, deserialize_with = "some_hex")]
    pub roof_colour: Option<[u8; 3]>,
    /// The window colour; none when absent.
    #[serde(default, deserialize_with = "some_hex")]
    pub windows: Option<[u8; 3]>,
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

impl Template for Building {
    const NAME: &'static str = "building";
    const FLOOR: u32 = 10;
    type Params = BuildingParams;

    fn check(p: &BuildingParams) -> Result<(), String> {
        check(p)
    }

    fn build(p: &BuildingParams, site: &Site, m: &mut Model) {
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
            if fallback.tris() <= site.budget {
                let [w, h, l] = site.size;
                let solid = fallback.fit([-w / 2.0, 0.0, -l / 2.0], [w / 2.0, h, l / 2.0]);
                m.add(solid, p.wall, Look::Flat);
            }
            return;
        }
        m.push(parts(p, site, chosen));
    }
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
    parts(p, site, d).tris()
}

/// The model of `p` at `site` with detail `d`, in metres.
fn parts(p: &BuildingParams, site: &Site, d: BuildingDetail) -> Model {
    let [w, h, l] = site.size;
    let mut out = Model::new();
    for mass in &p.masses {
        let wall = mass.wall.unwrap_or(p.wall);
        let wall_colour = Colour(wall);
        let roof_rgb = mass
            .roof_colour
            .or(p.roof_colour)
            .unwrap_or_else(|| darker(wall, 0.3));
        let roof_colour = Colour(roof_rgb);
        let [fx0, fz0, fx1, fz1] = mass.rect;
        let mut rect = [
            (fx0 - 0.5) * w,
            (fz0 - 0.5) * l,
            (fx1 - 0.5) * w,
            (fz1 - 0.5) * l,
        ];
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
            if let Some(bands_) = &mass.bands {
                patches.extend(wall_bands(bands_));
            } else if let (Some(ink), true) = (win, d.windows) {
                let panes = if d.panes {
                    (fw / PANE_PITCH).round().clamp(1.0, 10.0)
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
                patches.extend(windows(Colour(ink), storeys, panes, margin));
            }
            let mut extra = Model::new();
            if Some(k) == front {
                if let Some(ink) = mass.door {
                    patches.push(door([fw, fh], mass.door_at, Colour(ink)));
                }
                if let Some(e) = mass.emblem {
                    let (holes, solids) = emblem(
                        face,
                        e.shape,
                        Colour(e.colour),
                        wall_colour,
                        e.at,
                        e.size * fh,
                    );
                    patches.extend(holes);
                    extra.push(solids);
                }
                if let Some(sign) = mass.sign {
                    let at = mass.sign_at.unwrap_or(SIGN);
                    patches.push(Patch::new(at, Colour(sign)));
                    if let (Some(text), true) = (&mass.text, d.text) {
                        let ink = Colour(mass.ink.unwrap_or_else(|| contrast(sign)));
                        patches.extend(letters(text, ink, at, [fw, fh]));
                    }
                    if let (Some(sym), true) = (mass.symbol, d.text) {
                        let ink = Colour(mass.ink.unwrap_or_else(|| contrast(sign)));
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
            let mut painted = paint(face, wall_colour, &patches);
            painted.push(extra);
            out.push(painted);
        }
        if let Some((face, a)) = hung {
            let [_, fh] = face.size();
            let deep = match p.front {
                Side::N | Side::S => (mass.rect[3] - mass.rect[1]) * l,
                Side::E | Side::W => (mass.rect[2] - mass.rect[0]) * w,
            } * a.depth.clamp(0.0, 0.5);
            let inks: Vec<Colour> = a.colours.iter().copied().map(Colour).collect();
            out.push(awning(
                &face,
                [0.0, 1.0],
                a.at,
                deep,
                (deep * 0.4).min(fh * a.at),
                &inks,
                a.stripes,
            ));
        }
        if y0 > 0.0 {
            let ring3: Vec<[f32; 3]> = ring.iter().map(|q| [q[0], y0, q[1]]).collect();
            out.add(
                fan(&ring3, [0.0, -1.0, 0.0]),
                Colour(darker(wall, 0.2)),
                Look::Flat,
            );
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
                wall_colour,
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
                out.add(s, Colour(darker(wall, 0.1)), Look::Flat);
            }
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
    let colours: Vec<Colour> = b.colours.iter().copied().map(Colour).collect();
    if b.check {
        checks(&colours, b.n, rows)
    } else {
        // `y` bands stack up the wall; `x` or `z` stripes stand along it.
        stripes(&colours, b.n, b.across == Axis::Y)
    }
}

/// The patches of `b` on a flat roof, whose `s` runs along `z` and `t` along `x`: a chequer
/// has `n` columns across `x` and `rows` along `z`.
fn roof_bands(b: &Bands) -> Vec<Patch> {
    let rows = if b.rows == 0 { b.n } else { b.rows };
    let colours: Vec<Colour> = b.colours.iter().copied().map(Colour).collect();
    if b.check {
        checks(&colours, rows, b.n)
    } else {
        stripes(&colours, b.n, b.across == Axis::X)
    }
}

/// Whether `v` sits on the 0.05 grid.
fn on_grid(v: f32) -> bool {
    ((v / GRID).round() * GRID - v).abs() < 1e-4
}

/// The checks a parse cannot make: see [`Template::check`].
fn check(p: &BuildingParams) -> Result<(), String> {
    check_up_to(p, MASSES)
}

/// [`check`] with at most `most` masses.
pub(crate) fn check_up_to(p: &BuildingParams, most: usize) -> Result<(), String> {
    if p.masses.is_empty() || p.masses.len() > most {
        return Err(format!("{} masses; give 1 to {most}", p.masses.len()));
    }
    let (mut lo, mut hi, mut top, mut floor) = ([1.0f32; 2], [0.0f32; 2], 0.0f32, 1.0f32);
    for (k, m) in p.masses.iter().enumerate() {
        let [x0, z0, x1, z1] = m.rect;
        let all = [x0, z0, x1, z1, m.h, m.y0];
        if let Some(v) = all.iter().find(|v| !on_grid(**v)) {
            return Err(format!("mass {k}: {v} is off the {GRID} grid"));
        }
        if !(0.0..=1.0).contains(&x0)
            || !(0.0..=1.0).contains(&z1)
            || x0 >= x1
            || z0 >= z1
            || x1 > 1.0
            || z0 < 0.0
        {
            return Err(format!(
                "mass {k}: box {:?} is not inside 0..1 with x0 < x1 and z0 < z1",
                m.rect
            ));
        }
        if m.h <= 0.0 || m.y0 < 0.0 || m.y0 + m.h > 1.0 + 1e-4 {
            return Err(format!("mass {k}: y0 {} and h {} leave the box", m.y0, m.h));
        }
        if !m.roof.fits(m.plan) {
            return Err(format!(
                "mass {k}: a {:?} roof does not fit a {:?} plan",
                m.roof, m.plan
            ));
        }
        if m.pitch.is_some_and(|v| !(0.0..=0.95).contains(&v)) {
            return Err(format!("mass {k}: pitch outside 0..0.95"));
        }
        if m.storeys.unwrap_or(p.storeys) > STOREYS {
            return Err(format!("mass {k}: more than {STOREYS} storeys"));
        }
        for b in [&m.bands, &m.roof_bands].into_iter().flatten() {
            if b.colours.is_empty() || b.n == 0 {
                return Err(format!("mass {k}: bands need colours and n above 0"));
            }
        }
        if let Some(a) = &m.awning
            && (a.colours.is_empty()
                || !(0.0..=0.5).contains(&a.depth)
                || !(0.0..=1.0).contains(&a.at))
        {
            return Err(format!(
                "mass {k}: an awning needs colours, depth 0..0.5 and at 0..1"
            ));
        }
        if (m.text.is_some() || m.symbol.is_some()) && m.sign.is_none() {
            return Err(format!("mass {k}: text or a symbol needs a sign"));
        }
        lo = [lo[0].min(x0), lo[1].min(z0)];
        hi = [hi[0].max(x1), hi[1].max(z1)];
        top = top.max(m.y0 + m.h);
        floor = floor.min(m.y0);
    }
    let spans = lo.iter().all(|v| v.abs() < 1e-4) && hi.iter().all(|v| (v - 1.0).abs() < 1e-4);
    if (!p.open_under && (!spans || floor.abs() > 1e-4)) || (top - 1.0).abs() > 1e-4 {
        return Err(
            "the masses must reach every side of the box: 0..1 across, along and up".into(),
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::template::check_row;
    use crate::testing::{CheckOpts, TemplateCase, check_template};

    fn row(text: &str) -> toml::Value {
        toml::from_str::<toml::Value>(&format!("p = {text}")).unwrap()["p"].clone()
    }

    fn case(label: &'static str, text: &'static str) -> TemplateCase<'static, BuildingParams> {
        let params: BuildingParams = row(text).try_into().unwrap();
        TemplateCase {
            label,
            params,
            toml: text,
            flat: false,
        }
    }

    const ROWS: [&str; 4] = [
        r##"{ wall = "#8a5c3c", windows = "#3c3c4c", storeys = 2, masses = [ { box = [0, 0, 1, 1], h = 1, door = "#4c3024", sign = "#c8a048", text = "SALOON", awning = { colours = ["#7c3c2c", "#d8d0c0"] } } ] }"##,
        r##"{ wall = "#a8b898", masses = [ { box = [0, 0, 0.65, 1], h = 1, roof = "gable" }, { box = [0.65, 0.2, 1, 0.8], h = 0.7, roof = "shed", wall = "#9c8494" } ] }"##,
        r##"{ wall = "#7c7c4c", masses = [ { plan = "octagon", box = [0, 0, 1, 1], h = 1, roof = "cone", roof_colour = "#5c643c" } ] }"##,
        r##"{ wall = "#d8d8d0", windows = "#405060", storeys = 3, masses = [ { box = [0, 0, 1, 1], h = 1, roof = "barrel", emblem = { shape = "cross", colour = "#c03030", at = [0.5, 0.8], size = 0.2 } }, { box = [0.1, 0, 0.3, 0.2], h = 0.3, roof = "hip", roof_bands = { colours = ["#c03030", "#f0f0f0"], n = 4, check = true } } ] }"##,
    ];

    /// A mass standing on a crenellated one starts at its lowered roof, so nothing floats.
    #[test]
    fn a_mass_on_battlements_stands_on_the_lowered_roof() {
        let p: BuildingParams = row(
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
        let mesh =
            parts(&p, &site, d).finish_with([10.0, 10.0, 10.0], crate::model::FitMode::Exact);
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
    fn rows_fill_their_box_within_budget() {
        let cases = [
            case("saloon", ROWS[0]),
            case("gable-and-shed", ROWS[1]),
            case("octagon-cone", ROWS[2]),
            case("barrel-and-emblem", ROWS[3]),
        ];
        check_template::<Building>(
            &cases,
            &[(20, 1), (44, 1), (100, 1), (100, 2000), (200, 1), (2500, 1)],
            CheckOpts {
                fit: Building::FIT,
                closed_solids: false,
                allow_empty: false,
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
            let p: BuildingParams = toml::Value::try_into(row(text)).unwrap();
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
                    Building::build(&p, &site, &mut m);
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
    fn a_tight_budget_drops_panes_first() {
        let p: BuildingParams = toml::Value::try_into(row(ROWS[0])).unwrap();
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
            assert!(check_row("building", row(bad)).is_err(), "{bad}");
        }
        for good in ROWS {
            check_row("building", row(good)).unwrap();
        }
    }
}
