//! The wall recipe (#2576, #2348, #2334, #3086, #3462): painted scenery, ruins, a portal, a road
//! barrier, a castle curtain wall, a castle tower and a whole castle ring.
//!
//! The kinds are painted backdrops, flats and mural stages, ruins (a roofless house shell, an
//! arched wall, a chimney breast, a broken L), a stone portal house, a concrete road barrier with
//! spaced green anti-glare paddles, a stone castle curtain-wall segment joining the round castle
//! tower, the tower itself with its open top, and a low-detail far castle ring in a moat.
//! Each kind paints or stacks simple boxes and prisms in the site box's fractions.

use core::f32::consts::PI;

use serde::Deserialize;

use crate::parts::arcade::{Arcade, Head, arcade};
use crate::parts::cable::strut;
use crate::prelude::*;
use crate::recipes::quarter_turned;
use crate::solid::{BottomCap, PrismSpec, SideShading, cross, dot, facing, prism, taper_box, unit};

/// The wall recipe.
#[derive(Clone, Copy, Debug)]
pub struct Wall;

/// Which wall a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A painted mountain scene on a back frame.
    Backdrop,
    /// A flat canvas on a back toggle frame with pale front trim.
    Flat,
    /// A small stage with a floor, painted back wall, wing flats and footlights.
    MuralStage,
    /// A roofless gabled house shell with open windows and doorways and a floor.
    RuinShell,
    /// A ruined wall with a round-headed doorway and a stepped return.
    RuinArch,
    /// A brick chimney breast and stack with a fireplace, on a scorched pad with fallen bricks.
    RuinChimney,
    /// An L of broken wall stepping down from a high corner, with fallen blocks.
    RuinWall,
    /// A tapered stone foot carrying a deep dark round-headed mouth between sloping shoulders.
    PortalHouse,
    /// A concrete road barrier with spaced green anti-glare paddles on top.
    JerseyBarrier,
    /// A small round castle tower with an open, sunken top.
    CastleTower,
    /// A stone castle curtain-wall segment with a walkway between two crenellated parapets.
    Stone,
    /// A whole castle seen from afar: a crenellated ring in a moat, with turrets and a gate.
    CastleRing,
}

/// A flat's canvas colour, or a ruin shell's wall colour.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Style {
    /// An olive canvas.
    Olive,
    /// A brick-red canvas.
    Brick,
    /// Grey stone ruin walls.
    Grey,
    /// Grey-brown ruin walls.
    Brown,
    /// Dark brown ruin walls.
    Dark,
}

/// A ground feature a wall row may ask for.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Feature {
    /// A green lawn under the whole box.
    Lawn,
    /// Two charred roof beams fallen across the shell.
    Beams,
}

/// What a wall row says.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which wall it is.
    pub kind: Kind,
    /// The flat's canvas colour or the ruin shell's wall colour; required for `flat`, optional for `ruin_shell`, rejected for other kinds.
    #[serde(default)]
    pub style: Option<Style>,
    /// Features; only `ruin_shell` takes `lawn` and `beams`.
    #[serde(default)]
    pub features: Vec<Feature>,
    /// The side the gate faces; only `castle_ring` takes it, defaulting to `s` (`-z`).
    #[serde(default)]
    pub front: Option<Side>,
}

/// The mountain picture's sky.
const SKY: Colour = Colour::hex(0x88_b8_e0);
/// The mountain picture's foothill band.
const BAND: Colour = Colour::hex(0x5a_80_40);
/// The mountain picture's peaks.
const PEAK: Colour = Colour::hex(0x9c_74_4c);
/// The mountain picture's snow caps.
const CAP: Colour = Colour::hex(0xf4_f4_f4);
/// The dark timber frame.
const FRAME: Colour = Colour::hex(0x4a_3020);
/// The olive flat canvas.
const OLIVE: Colour = Colour::hex(0x7c_7a_3c);
/// The brick flat canvas.
const BRICK: Colour = Colour::hex(0x8c_4a_38);
/// The pale front trim.
const TRIM: Colour = Colour::hex(0xf0_f0_e8);
/// The mural stage's floor and lip.
const STAGE: Colour = Colour::hex(0x7a_50_34);
/// The mural stage's back wall.
const MURAL_WALL: Colour = Colour::hex(0x84_5c_40);
/// The mural stage's wing flats.
const WING: Colour = Colour::hex(0xa8_80_58);
/// The mural stage's footlights.
const LAMP: Colour = Colour::hex(0xd8_b0_40);
/// Grey stone ruin walls.
const RUIN_GREY: Colour = Colour::hex(0xa0_98_98);
/// Grey-brown ruin walls.
const RUIN_BROWN: Colour = Colour::hex(0x6a_5a_5a);
/// Dark brown ruin walls.
const RUIN_DARK: Colour = Colour::hex(0x3c_34_34);
/// The ruin shell's floor.
const RUIN_FLOOR: Colour = swatch::ROOF_WOOD;
/// The darkest tone of the portal house's mouth lining.
const HOLE: Colour = swatch::BLACK;
/// The lawn under a ruin shell.
const LAWN: Colour = swatch::GRASS;
/// Ivy on a ruin shell pier; a foliage tone, never the lawn colour itself.
const IVY: Colour = swatch::FOLIAGE_DARK;
/// The ruined arch wall's stone.
const ARCH_WALL: Colour = swatch::ROOF_WOOD;
/// Loose rubble at the foot of the ruined arch.
const RUBBLE: Colour = Colour::hex(0x7a_5a_48);
/// The chimney ruin's red brick.
const RUIN_BRICK: Colour = Colour::hex(0x8f_4433);
/// The burnt ground under the chimney ruin.
const SCORCHED: Colour = Colour::hex(0x6b_4a34);
/// A fallen, charred roof beam; darker would snap to the blue of the walls.
const CHARRED: Colour = Colour::hex(0x5c_4030);
/// A lighter course across the chimney stack.
const CHIMNEY_COURSE: Colour = Colour::hex(0x93_6f_55);
/// The dark fireplace opening.
const FIREPLACE: Colour = Colour::hex(0x2c_20_20);

/// How far a face may lie from a painted mark's plane, in metres.
const PAINT_REACH: f32 = 0.005;
/// The three peak apex x fractions of the scene width.
const PEAK_X: [f32; 3] = [0.2, 0.5, 0.8];
/// The three peak apex y fractions of the scene height.
const PEAK_Y: [f32; 3] = [0.75, 0.92, 0.70];
/// A peak's base width as a share of the scene width.
const PEAK_WIDTH: f32 = 0.4;
/// The backdrop's horizontal battens, as y ranges.
const BATTENS: [[f32; 2]; 2] = [[0.05, 0.12], [0.88, 0.95]];
/// The backdrop's upright x centres.
const UPRIGHTS: [f32; 4] = [0.02, 0.35, 0.65, 0.98];
/// An upright's width, as a fraction of the box width.
const UPRIGHT_WIDTH: f32 = 0.015;
/// The wing flats' x ranges.
const WINGS: [[f32; 2]; 2] = [[0.04, 0.10], [0.90, 0.96]];
/// The footlights' x centres.
const FOOTLIGHTS: [f32; 4] = [0.2, 0.4, 0.6, 0.8];
/// A footlight's width, as a fraction of the box width.
const FOOTLIGHT_WIDTH: f32 = 0.04;
/// The jersey barrier's dark drainage slots and connector pins.
const BARRIER_DARK: Colour = Colour::hex(0x44_44_44);

impl Recipe for Wall {
    const NAME: &'static str = "wall";
    const FLOOR: u32 = 10;
    const FIT: FitMode = FitMode::Exact;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let Ok(bounds) = site.box3() else {
            return;
        };
        let mut budget = site.budget();
        match p.kind {
            Kind::Backdrop => backdrop(bounds, &mut budget, m),
            Kind::Flat => flat(bounds, p.style.unwrap_or(Style::Olive), &mut budget, m),
            Kind::MuralStage => mural_stage(bounds, &mut budget, m),
            Kind::RuinShell => {
                let style = p.style.unwrap_or(Style::Grey);
                let lawn = p.features.contains(&Feature::Lawn);
                let beams = p.features.contains(&Feature::Beams);
                let [w, _, l] = bounds.size();
                quarter_turned(bounds, w > l, m, |b, child| {
                    let b = shell_frame(b, lawn);
                    ruin_shell(b, style, lawn, &mut budget, child);
                    if beams {
                        fallen_beams(b, &mut budget, child);
                    }
                });
            }
            Kind::RuinArch => ruin_arch(bounds, site.detail(), &mut budget, m),
            Kind::RuinChimney => ruin_chimney(bounds, &mut budget, m),
            Kind::RuinWall => ruin_wall(bounds, &mut budget, m),
            Kind::PortalHouse => {
                let mut spare = budget;
                if !portal_house(bounds, 0.965, &mut spare, m) {
                    // Without the budget for the cap, the back wall reaches the top instead.
                    *m = Model::new();
                    portal_house(bounds, 1.0, &mut budget, m);
                }
            }
            Kind::JerseyBarrier => jersey_barrier(bounds, &mut budget, m),
            Kind::CastleTower => castle_tower(bounds, &mut budget, m),
            Kind::Stone => {
                let [w, _, l] = bounds.size();
                quarter_turned(bounds, l > w, m, |b, child| {
                    stone_wall(b, &mut budget, child);
                });
            }
            Kind::CastleRing => castle_ring(bounds, p.front.unwrap_or_default(), &mut budget, m),
        }
        // Below one box's triangles, keep a recognisable ten-triangle box so the model still
        // fills its box at the floor.
        if m.bounds().is_none() {
            add_solid(
                m,
                &mut budget,
                taper_box([0.0; 4], false).fit_box(bounds),
                FRAME,
            );
        }
    }

    fn check(p: &Params) -> Result<(), RecipeError> {
        match p.kind {
            Kind::Flat => match p.style {
                Some(Style::Olive | Style::Brick) => {}
                None => return Err(RecipeError::invalid("flat needs a style")),
                Some(_) => {
                    return Err(RecipeError::invalid("flat style must be olive or brick"));
                }
            },
            Kind::RuinShell => match p.style {
                None | Some(Style::Grey | Style::Brown | Style::Dark) => {}
                Some(_) => {
                    return Err(RecipeError::invalid(
                        "ruin_shell style must be grey, brown or dark",
                    ));
                }
            },
            Kind::Backdrop
            | Kind::MuralStage
            | Kind::RuinArch
            | Kind::RuinChimney
            | Kind::RuinWall
            | Kind::PortalHouse
            | Kind::JerseyBarrier
            | Kind::CastleTower
            | Kind::CastleRing
            | Kind::Stone => {
                if p.style.is_some() {
                    return Err(RecipeError::invalid(
                        "style is only for flat and ruin_shell",
                    ));
                }
            }
        }
        if p.front.is_some() && p.kind != Kind::CastleRing {
            return Err(RecipeError::invalid("front is only for castle_ring"));
        }
        if !p.features.is_empty() && p.kind != Kind::RuinShell {
            return Err(RecipeError::invalid("features are only for ruin_shell"));
        }
        Ok(())
    }
}

/// Adds a one-solid child to `m` when `budget` can pay it.
fn add_solid(m: &mut Model, budget: &mut Budget, solid: Solid, colour: Colour) {
    m.try_add_solid(budget, solid, colour, Look::Flat);
}

/// Adds a closed box over box fractions `lo` to `hi` in `colour`.
fn add_box(
    m: &mut Model,
    budget: &mut Budget,
    bounds: Box3,
    lo: [f32; 3],
    hi: [f32; 3],
    colour: Colour,
) {
    m.try_add_box(budget, bounds.point_at(lo), bounds.point_at(hi), colour);
}

/// Paints the flat convex polygon `corners` in `colour` on the faces it lies on, which face the
/// `out` side of it. Lay it only after those faces went in.
fn paint(m: &mut Model, budget: &mut Budget, corners: &[[f32; 3]], out: [f32; 3], colour: Colour) {
    let [o, a, b, ..] = corners else {
        return;
    };
    let edge = |p: &[f32; 3]| [p[0] - o[0], p[1] - o[1], p[2] - o[2]];
    let mut n = unit(cross(edge(a), edge(b)));
    if dot(n, out) < 0.0 {
        n = n.map(|v| -v);
    }
    let up = if n[1].abs() > 0.9 {
        [0.0, 0.0, -1.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let u = unit(cross(up, n));
    let v = cross(n, u);
    let ring: Vec<[f32; 2]> = corners
        .iter()
        .map(|p| [dot(edge(p), u), dot(edge(p), v)])
        .collect();
    let frame = FaceFrame { o: *o, u, v };
    m.try_decal(budget, &frame, PAINT_REACH, &ring, colour);
}

/// Paints the mountain picture's foothills and peaks over `x0..x1`, `y0..y1` on the face at `z`
/// looking `+z`, the caps last.
fn scene(m: &mut Model, budget: &mut Budget, x0: f32, x1: f32, y0: f32, y1: f32, z: f32) {
    let out = [0.0, 0.0, 1.0];
    let band_top = y0 + 0.25 * (y1 - y0);
    let band = [
        [x0, y0, z],
        [x1, y0, z],
        [x1, band_top, z],
        [x0, band_top, z],
    ];
    paint(m, budget, &band, out, BAND);
    let width = x1 - x0;
    let height = y1 - y0;
    let base_half = 0.5 * PEAK_WIDTH * width;
    for (&fx, fy) in PEAK_X.iter().zip(PEAK_Y) {
        let cx = x0 + fx * width;
        let apex = y0 + fy * height;
        let peak = [
            [cx - base_half, band_top, z],
            [cx + base_half, band_top, z],
            [cx, apex, z],
        ];
        paint(m, budget, &peak, out, PEAK);
        let cap_base = apex - 0.2 * (apex - band_top);
        let cap_half = base_half * 0.2;
        let cap = [
            [cx - cap_half, cap_base, z],
            [cx + cap_half, cap_base, z],
            [cx, apex, z],
        ];
        paint(m, budget, &cap, out, CAP);
    }
}

/// Builds a painted backdrop with its back frame.
fn backdrop(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    // The canvas reaches from the frame to the front of the box.
    let sky = m.try_add_box(budget, bounds.point_at([0.0, 0.0, 0.4]), bounds.max(), SKY);
    if sky {
        scene(
            m,
            budget,
            bounds.min()[0],
            bounds.max()[0],
            bounds.min()[1],
            bounds.max()[1],
            bounds.max()[2],
        );
    }
    for [y0, y1] in BATTENS {
        add_box(m, budget, bounds, [0.0, y0, 0.0], [1.0, y1, 0.4], FRAME);
    }
    let half = UPRIGHT_WIDTH / 2.0;
    for &x in &UPRIGHTS {
        add_box(
            m,
            budget,
            bounds,
            [x - half, 0.0, 0.0],
            [x + half, 1.0, 0.4],
            FRAME,
        );
    }
}

/// Builds a flat canvas with its frame, back toggle and front trim.
fn flat(bounds: Box3, style: Style, budget: &mut Budget, m: &mut Model) {
    let canvas = match style {
        Style::Olive | Style::Grey | Style::Brown | Style::Dark => OLIVE,
        Style::Brick => BRICK,
    };
    add_box(
        m,
        budget,
        bounds,
        [0.02, 0.02, 0.4],
        [0.98, 0.98, 0.6],
        canvas,
    );
    add_box(m, budget, bounds, [0.0, 0.0, 0.3], [1.0, 0.02, 0.7], FRAME);
    add_box(m, budget, bounds, [0.0, 0.98, 0.3], [1.0, 1.0, 0.7], FRAME);
    add_box(
        m,
        budget,
        bounds,
        [0.0, 0.02, 0.3],
        [0.02, 0.98, 0.7],
        FRAME,
    );
    add_box(
        m,
        budget,
        bounds,
        [0.98, 0.02, 0.3],
        [1.0, 0.98, 0.7],
        FRAME,
    );
    add_box(m, budget, bounds, [0.0, 0.45, 0.0], [1.0, 0.52, 0.4], FRAME);
    add_box(m, budget, bounds, [0.48, 0.0, 0.0], [0.52, 1.0, 0.4], FRAME);
    add_box(
        m,
        budget,
        bounds,
        [0.02, 0.30, 0.6],
        [0.98, 0.34, 1.0],
        TRIM,
    );
    add_box(
        m,
        budget,
        bounds,
        [0.02, 0.02, 0.6],
        [0.98, 0.08, 1.0],
        TRIM,
    );
}

/// Builds a small mural stage: the painted wall at z = 0, the open front, lip and footlights at z = 1.
fn mural_stage(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    add_box(m, budget, bounds, [0.0, 0.0, 0.0], [1.0, 0.30, 1.0], STAGE);
    add_box(
        m,
        budget,
        bounds,
        [0.0, 0.30, 0.94],
        [1.0, 0.36, 1.0],
        STAGE,
    );
    // The wall stands on the stage, so no face of it lies in one of the stage's.
    let wall = m.try_add_box(
        budget,
        bounds.point_at([0.0, 0.30, 0.0]),
        bounds.point_at([1.0, 1.0, 0.12]),
        MURAL_WALL,
    );
    if wall {
        let [x0, y0, z] = bounds.point_at([0.04, 0.36, 0.12]);
        let [x1, y1, _] = bounds.point_at([0.96, 0.98, 0.12]);
        let sky = [[x0, y0, z], [x1, y0, z], [x1, y1, z], [x0, y1, z]];
        paint(m, budget, &sky, [0.0, 0.0, 1.0], SKY);
        scene(m, budget, x0, x1, y0, y1, z);
    }
    for [x0, x1] in WINGS {
        add_box(m, budget, bounds, [x0, 0.30, 0.12], [x1, 0.80, 0.45], WING);
    }
    let half = FOOTLIGHT_WIDTH / 2.0;
    for &x in &FOOTLIGHTS {
        add_box(
            m,
            budget,
            bounds,
            [x - half, 0.36, 0.94],
            [x + half, 0.40, 1.0],
            LAMP,
        );
    }
}

/// The box a ruin shell's shares are taken in, around its own box `b`. The front gable's peak,
/// at 0.95 of its height, reaches the top of `b`; without a lawn the walls, at 0.20 and 0.80
/// across and 0.12 and 0.88 along, reach the sides of `b`.
fn shell_frame(b: Box3, lawn: bool) -> Box3 {
    let [w, h, l] = b.size();
    let [x0, y0, z0] = b.min();
    let [x1, _, z1] = b.max();
    let (px, pz) = if lawn {
        (0.0, 0.0)
    } else {
        (w / 0.60, l / 0.76)
    };
    let (px, pz) = (0.20 * px, 0.12 * pz);
    Box3::from_min_max([x0 - px, y0, z0 - pz], [x1 + px, y0 + h / 0.95, z1 + pz]).unwrap_or(b)
}

/// Builds a roofless house shell with a floor, open windows and doorways, and an optional lawn.
/// The lawn rows (`0x406E`, `0x406F`) draw an asymmetric collapsed-corner ruin so their outline
/// diverges from the game's symmetric gabled shell while leaving the bare rows untouched.
fn ruin_shell(bounds: Box3, style: Style, lawn: bool, budget: &mut Budget, m: &mut Model) {
    let wall = match style {
        Style::Brown => RUIN_BROWN,
        Style::Dark => RUIN_DARK,
        Style::Olive | Style::Brick | Style::Grey => RUIN_GREY,
    };
    if lawn {
        add_box(m, budget, bounds, [0.0, 0.0, 0.0], [1.0, 0.02, 1.0], LAWN);
        m.ground(GroundKind::Grass, |c| c == LAWN.0);
        let base = 0.02;
        // Floor slab inside the footprint.
        add_box(
            m,
            budget,
            bounds,
            [0.14, base, 0.16],
            [0.80, base + 0.02, 0.84],
            RUIN_FLOOR,
        );
        // Standing -x long wall pierced by two narrow tall slot windows (distinct from one broad
        // centred window).
        add_box(
            m,
            budget,
            bounds,
            [0.10, base, 0.12],
            [0.14, 0.64, 0.28],
            wall,
        );
        add_box(
            m,
            budget,
            bounds,
            [0.10, base, 0.28],
            [0.14, 0.24, 0.40],
            wall,
        );
        add_box(
            m,
            budget,
            bounds,
            [0.10, 0.56, 0.28],
            [0.14, 0.64, 0.40],
            wall,
        );
        add_box(
            m,
            budget,
            bounds,
            [0.10, base, 0.40],
            [0.14, 0.64, 0.56],
            wall,
        );
        add_box(
            m,
            budget,
            bounds,
            [0.10, base, 0.56],
            [0.14, 0.24, 0.68],
            wall,
        );
        add_box(
            m,
            budget,
            bounds,
            [0.10, 0.56, 0.56],
            [0.14, 0.64, 0.68],
            wall,
        );
        add_box(
            m,
            budget,
            bounds,
            [0.10, base, 0.68],
            [0.14, 0.64, 0.88],
            wall,
        );
        // Collapsed +x long wall stepped down to knee-height rubble, opening the corner.
        add_box(
            m,
            budget,
            bounds,
            [0.78, base, 0.12],
            [0.82, 0.34, 0.36],
            wall,
        );
        add_box(
            m,
            budget,
            bounds,
            [0.78, base, 0.36],
            [0.82, 0.18, 0.62],
            wall,
        );
        add_box(
            m,
            budget,
            bounds,
            [0.78, base, 0.62],
            [0.82, 0.11, 0.88],
            wall,
        );
        // Asymmetric broken half-gable front wall with an off-centre tall doorway peaking at 0.95.
        let front = [
            [0.10, base],
            [0.24, base],
            [0.24, 0.54],
            [0.46, 0.54],
            [0.46, base],
            [0.82, base],
            [0.82, 0.22],
            [0.68, 0.30],
            [0.62, 0.46],
            [0.54, 0.62],
            [0.44, 0.78],
            [0.32, 0.95],
            [0.19, 0.79],
            [0.10, 0.64],
        ];
        add_gable(m, budget, bounds, &front, 0.84, 0.88, wall);
        // Jagged stepped back wall with an off-centre breach instead of a centred doorway.
        let back = [
            [0.10, base],
            [0.44, base],
            [0.44, 0.40],
            [0.60, 0.40],
            [0.60, base],
            [0.82, base],
            [0.82, 0.34],
            [0.66, 0.38],
            [0.58, 0.49],
            [0.40, 0.54],
            [0.26, 0.61],
            [0.10, 0.64],
        ];
        add_gable(m, budget, bounds, &back, 0.12, 0.16, wall);
        // Stub corner chimney rising outside the -x, -z corner.
        add_box(
            m,
            budget,
            bounds,
            [0.06, base, 0.04],
            [0.22, 0.78, 0.12],
            RUIN_DARK,
        );
        // Interior low partition wall stub dividing the floor.
        add_box(
            m,
            budget,
            bounds,
            [0.14, base + 0.02, 0.46],
            [0.50, 0.28, 0.50],
            wall,
        );
        // Rubble scatter spilled across the collapsed +x corner.
        for (lo, hi) in [
            ([0.82, base, 0.20], [0.95, base + 0.06, 0.34]),
            ([0.83, base, 0.42], [0.96, base + 0.05, 0.55]),
            ([0.82, base, 0.62], [0.97, base + 0.08, 0.76]),
            ([0.84, base, 0.78], [0.96, base + 0.05, 0.92]),
            ([0.66, base + 0.02, 0.66], [0.78, base + 0.09, 0.79]),
            ([0.85, base + 0.06, 0.66], [0.93, base + 0.13, 0.74]),
        ] {
            add_box(m, budget, bounds, lo, hi, wall);
        }
        // Climbing ivy patches on the tall -x outer wall clear of both slot windows.
        for (lo, hi) in [
            ([0.08, 0.14, 0.14], [0.10, 0.46, 0.26]),
            ([0.08, 0.18, 0.42], [0.10, 0.56, 0.54]),
            ([0.08, 0.26, 0.70], [0.10, 0.60, 0.84]),
        ] {
            add_box(m, budget, bounds, lo, hi, IVY);
        }
        return;
    }
    let base = 0.0;
    // The floor lies inside the walls, so no face of it lies in one of theirs.
    add_box(
        m,
        budget,
        bounds,
        [0.24, base, 0.16],
        [0.76, base + 0.02, 0.84],
        RUIN_FLOOR,
    );
    let sides = [[0.20, 0.24], [0.76, 0.80]];
    for &[x0, x1] in &sides {
        // Pier, sill, pier and lintel round one broad open window in the middle.
        add_box(m, budget, bounds, [x0, base, 0.12], [x1, 0.62, 0.37], wall);
        add_box(m, budget, bounds, [x0, base, 0.37], [x1, 0.20, 0.63], wall);
        add_box(m, budget, bounds, [x0, base, 0.63], [x1, 0.58, 0.88], wall);
        add_box(m, budget, bounds, [x0, 0.54, 0.37], [x1, 0.60, 0.63], wall);
    }
    let front = [
        [0.20, base],
        [0.35, base],
        [0.35, 0.50],
        [0.65, 0.50],
        [0.65, base],
        [0.80, base],
        [0.80, 0.62],
        [0.67, 0.765],
        [0.63, 0.71],
        [0.60, 0.815],
        [0.50, 0.95],
        [0.20, 0.62],
    ];
    add_gable(m, budget, bounds, &front, 0.84, 0.88, wall);
    let back = [
        [0.20, base],
        [0.35, base],
        [0.35, 0.50],
        [0.65, 0.50],
        [0.65, base],
        [0.80, base],
        [0.80, 0.56],
        [0.64, 0.56],
        [0.60, 0.63],
        [0.52, 0.63],
        [0.48, 0.70],
        [0.42, 0.70],
        [0.37, 0.79],
        [0.34, 0.80],
        [0.31, 0.76],
        [0.20, 0.72],
    ];
    add_gable(m, budget, bounds, &back, 0.12, 0.16, wall);
}

/// An L of rust-brown wall stepping down from the `+x -z` corner, with fallen blocks.
fn ruin_wall(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    // The long run along z at the `+x` side, then the short return along x at `-z`.
    let run = [1.0, 0.82, 0.6, 0.38];
    for (k, &top) in run.iter().enumerate() {
        let z0 = k as f32 * 0.25;
        add_box(
            m,
            budget,
            bounds,
            [0.86, 0.0, z0],
            [1.0, top, z0 + 0.25],
            ARCH_WALL,
        );
    }
    let ret = [0.9, 0.68, 0.45];
    let step = 0.86 / ret.len() as f32;
    for (k, &top) in ret.iter().enumerate() {
        let x1 = step * (ret.len() - k) as f32;
        add_box(
            m,
            budget,
            bounds,
            [x1 - step, 0.0, 0.0],
            [x1, top, 0.14],
            ARCH_WALL,
        );
    }
    add_box(
        m,
        budget,
        bounds,
        [0.08, 0.0, 0.5],
        [0.36, 0.1, 0.66],
        RUBBLE,
    );
    add_box(
        m,
        budget,
        bounds,
        [0.58, 0.0, 0.75],
        [0.7, 0.06, 0.88],
        RUBBLE,
    );
    // What is left of the floor, broken into two slabs.
    for (x, z) in [([0.0, 0.86], [0.14, 0.62]), ([0.34, 0.86], [0.62, 0.92])] {
        add_box(
            m,
            budget,
            bounds,
            [x[0], 0.0, z[0]],
            [x[1], 0.015, z[1]],
            FLAGSTONE,
        );
    }
}

/// The ruin wall's floor slabs, a dark flagstone no swatch role names.
const FLAGSTONE: Colour = Colour::hex(0x6a_62_62);

/// The portal house's stone, shifted to a cool slate-grey distinct from the game's warm stone.
const PORTAL_STONE: Colour = Colour::rgb(112, 118, 130);
/// The portal house's dressed stone trim, pale warm limestone for crisp arch and pilaster contrast.
const PORTAL_TRIM: Colour = Colour::rgb(190, 186, 178);
/// The portal house's pitched cap, shoulder copings and plinth: dark slate grey.
const PORTAL_CAP: Colour = Colour::rgb(72, 76, 86);
/// The mouth's lining from its front to its back, darkening inward; a ramp no swatch role names.
const LINING: [Colour; 3] = [Colour::hex(0x5a_5a_5a), Colour::hex(0x3a_3a_3a), HOLE];
/// The mouth's back wall, darker than `swatch::BLACK` so that the lining reads against it.
const MOUTH_BACK: Colour = Colour::hex(0x10_10_10);
/// The chords of the mouth's round head.
const MOUTH_SEGS: usize = 6;

/// The mouth's outline from the foot of its `+x` jamb over the head to the foot of the other, in
/// metres about its floor's middle, `grow` metres out from an opening `half` wide each side and
/// `spring` high to its springing.
fn mouth_outline(half: f32, spring: f32, rise: f32, grow: f32) -> Vec<[f32; 2]> {
    let mut out = vec![[half + grow, 0.0]];
    for k in 0..=MOUTH_SEGS {
        let (s, c) = (PI * k as f32 / MOUTH_SEGS as f32).sin_cos();
        out.push([(half + grow) * c, spring + (rise + grow) * s]);
    }
    out.push([-half - grow, 0.0]);
    out
}

/// Builds a battered stone portal house: a tapered foot, projecting corner pilasters flanking a
/// deep dark round-headed mouth, side wing copings, and a pitched slate gable cap reaching the top
/// of the box (with the back wall rising to `back_top` when the budget cannot afford the cap).
fn portal_house(b: Box3, back_top: f32, budget: &mut Budget, m: &mut Model) -> bool {
    let [w, h, _] = b.size();
    let z_at = |f: f32| b.point_at([0.0, 0.0, f])[2];
    let [cx, base, _] = b.point_at([0.5, 0.49, 0.0]);
    let mut foot = Model::new();
    let Ok(foot_box) = Box3::from_min_max(b.point_at([0.0; 3]), b.point_at([1.0, 0.5, 1.0])) else {
        return false;
    };
    foot.add(
        taper_box([0.05, 0.05, 0.02, 0.06], false).fit_box(foot_box),
        PORTAL_STONE,
        Look::Flat,
    );
    m.try_add(budget, foot);
    // The lining sits 0.004 of the width inside the opening, so the dark mouth is half the box.
    let (half, spring, rise) = (0.254 * w, 0.24 * h, 0.12 * h);
    if let Ok(block) = Solid::arch_opening(
        0.86 * w,
        0.415 * h,
        2.0 * half,
        spring + rise,
        spring,
        z_at(0.56) - z_at(0.07),
        MOUTH_SEGS,
    ) {
        let mid = f32::midpoint(z_at(0.07), z_at(0.56));
        add_solid(m, budget, block.translate([cx, base, mid]), PORTAL_STONE);
    }
    add_box(
        m,
        budget,
        b,
        [0.07, 0.485, 0.04],
        [
            0.93,
            if back_top >= 1.0 {
                1.0
            } else {
                back_top.min(0.905)
            },
            0.08,
        ],
        PORTAL_STONE,
    );
    // The lining and back wall, painted a little inside the opening, one child so that the mouth
    // is never half dark.
    let floor = b.point_at([0.0, 0.503, 0.0])[1];
    let inner = mouth_outline(half, spring, rise, -0.004 * w);
    let ring = |z: f32| -> Vec<[f32; 3]> {
        inner
            .iter()
            .map(|&[x, y]| [cx + x, (base + y).max(floor), z])
            .collect()
    };
    let mut mouth = Model::new();
    for (zs, colour) in [[0.56f32, 0.40], [0.40, 0.24], [0.24, 0.085]]
        .into_iter()
        .zip(LINING)
    {
        // Back to front, a loft would wind outward; reflecting its faces turns it inward.
        if let Ok(tube) = Solid::loft(
            &[ring(z_at(zs[1])), ring(z_at(zs[0]))],
            Caps::Neither,
            SideShading::Faceted,
        ) {
            mouth.add(inward(tube), colour, Look::Flat);
        }
    }
    mouth.add(
        facing(&ring(z_at(0.085)), [0.0, 0.0, 1.0]),
        MOUTH_BACK,
        Look::Flat,
    );
    m.try_add(budget, mouth);
    for x in [[0.075f32, 0.205], [0.795, 0.925]] {
        let p = |y: f32, z: f32| {
            let q = b.point_at([0.0, y, z]);
            [q[1], q[2]]
        };
        let Ok(side) = Profile::poly(&[p(0.485, 0.50), p(0.82, 0.50), p(0.485, 0.935)]) else {
            continue;
        };
        let xs = x.map(|f| b.point_at([f, 0.0, 0.0])[0]);
        if let Ok(wedge) = Solid::extrude(&side, Axis::X, xs[0]..xs[1], Caps::Both) {
            add_solid(m, budget, wedge, PORTAL_STONE);
        }
    }
    // Pitched slate gable cap peaking at y = 1.0 (8 tris), bought before the trim frame so that
    // the coarsest far row (0x0643, budget 200) keeps its pitched silhouette too.
    let capped = {
        let p = |y: f32, z: f32| {
            let q = b.point_at([0.0, y, z]);
            [q[1], q[2]]
        };
        let x0 = b.point_at([0.02, 0.0, 0.0])[0];
        let x1 = b.point_at([0.98, 0.0, 0.0])[0];
        Profile::poly(&[p(0.895, 0.01), p(1.0, 0.33), p(0.895, 0.65)])
            .ok()
            .and_then(|prof| Solid::extrude(&prof, Axis::X, x0..x1, Caps::Both).ok())
            .is_some_and(|gable| m.try_add_solid(budget, gable, PORTAL_CAP, Look::Flat))
    };
    let mut frame = mouth_outline(half, spring, rise, 0.035 * w);
    frame.extend(
        mouth_outline(half, spring, rise, -0.006 * w)
            .into_iter()
            .rev(),
    );
    let frame: Vec<_> = frame.into_iter().map(|[x, y]| [cx + x, base + y]).collect();
    if let Ok(profile) = Profile::poly(&frame)
        && let Ok(solid) = Solid::extrude(&profile, Axis::Z, z_at(0.55)..z_at(0.60), Caps::End)
    {
        add_solid(m, budget, solid, PORTAL_TRIM);
    }
    // Projecting rectangular corner pilasters flanking the portal block (stopping before z = 0.67
    // so the shoulder wing slopes remain clear). Caps sit below the gable soffit and proud of z.
    for [x0, x1] in [[0.01, 0.14], [0.86, 0.99]] {
        add_box(
            m,
            budget,
            b,
            [x0, 0.49, 0.05],
            [x1, 0.865, 0.58],
            PORTAL_STONE,
        );
        add_box(
            m,
            budget,
            b,
            [x0 - 0.01, 0.865, 0.02],
            [x1 + 0.01, 0.892, 0.62],
            PORTAL_TRIM,
        );
    }
    add_box(
        m,
        budget,
        b,
        [0.02, 0.462, 0.0],
        [0.98, 0.496, 0.97],
        PORTAL_TRIM,
    );
    for x in [[0.06f32, 0.22], [0.78, 0.94]] {
        let xs = x.map(|f| b.point_at([f, 0.0, 0.0])[0]);
        let ys = [0.835f32, 0.515].map(|f| b.point_at([0.0, f, 0.0])[1]);
        let coping = Solid::sloped_slab(SlopeAxis::Z, [z_at(0.52), z_at(0.935)], xs, ys, 0.03 * h);
        add_solid(m, budget, coping, PORTAL_CAP);
    }
    // The keystone, proud of the frame.
    let crown = spring + rise;
    let key = [
        [-0.03 * w, crown - 0.01 * w],
        [0.03 * w, crown - 0.01 * w],
        [0.05 * w, crown + 0.065 * w],
        [-0.05 * w, crown + 0.065 * w],
    ];
    let key = key.map(|[x, y]| [cx + x, base + y]);
    if let Ok(profile) = Profile::poly(&key)
        && let Ok(solid) = Solid::extrude(&profile, Axis::Z, z_at(0.55)..z_at(0.63), Caps::Both)
    {
        add_solid(m, budget, solid, PORTAL_TRIM);
    }
    add_box(m, budget, b, [0.0, 0.0, 0.0], [1.0, 0.03, 1.0], PORTAL_CAP);
    capped
}

/// `solid` with every face reversed, to be seen from inside.
fn inward(mut solid: Solid) -> Solid {
    for face in &mut solid.faces {
        face.v.swap(1, 2);
    }
    solid
}

/// Builds a concrete jersey barrier with painted drainage slots, spaced green anti-glare
/// paddles, and painted connector pins on its ends.
fn jersey_barrier(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    // The New Jersey profile in (y, z), metres: full-depth foot, gentle then steep slopes, flat top.
    let yz = |fy: f32, fz: f32| {
        let p = bounds.point_at([0.0, fy, fz]);
        [p[1], p[2]]
    };
    let profile = [
        yz(0.0, 0.0),
        yz(0.0, 1.0),
        yz(0.10, 1.0),
        yz(0.23, 0.78),
        yz(0.54, 0.66),
        yz(0.54, 0.34),
        yz(0.23, 0.22),
        yz(0.10, 0.0),
    ];
    let [x_lo, x_hi] = [bounds.min()[0], bounds.max()[0]];
    let solid = Profile::poly(&profile)
        .ok()
        .and_then(|p| Solid::extrude(&p, Axis::X, x_lo..x_hi, Caps::Both).ok());
    let body = solid.is_some_and(|s| m.try_add_solid(budget, s, swatch::CONCRETE, Look::Flat));
    // Ten upright paddles with wide gaps between them, the first's outer edge at x 0.02 and
    // the last's at x 0.98.
    let paddle_w = 0.038;
    let first_x = 0.02;
    let pitch = (0.98 - first_x - paddle_w) / 9.0;
    for k in 0..10 {
        let x0 = first_x + k as f32 * pitch;
        add_box(
            m,
            budget,
            bounds,
            [x0, 0.54, 0.47],
            [x0 + paddle_w, 1.0, 0.53],
            swatch::GREEN,
        );
    }
    if !body {
        return;
    }
    // Painted drainage slots in the foot.
    for [x0, x1] in [[0.22, 0.34], [0.66, 0.78]] {
        for (zf, normal) in [(0.0, [0.0, 0.0, -1.0]), (1.0, [0.0, 0.0, 1.0])] {
            let ring = [[x0, 0.02], [x1, 0.02], [x1, 0.08], [x0, 0.08]]
                .map(|[fx, fy]| bounds.point_at([fx, fy, zf]));
            paint(m, budget, &ring, normal, BARRIER_DARK);
        }
    }
    // Two painted connector pins on each end face, one above the other on its centre line.
    for (xf, normal) in [(0.0, [-1.0, 0.0, 0.0]), (1.0, [1.0, 0.0, 0.0])] {
        for [y0, y1] in [[0.16, 0.22], [0.32, 0.38]] {
            let ring = [[y0, 0.47], [y1, 0.47], [y1, 0.53], [y0, 0.53]]
                .map(|[fy, fz]| bounds.point_at([xf, fy, fz]));
            paint(m, budget, &ring, normal, BARRIER_DARK);
        }
    }
}

/// The castle tower's arrow-slit paint, which the island palette draws blue-black.
const CASTLE_SLIT: Colour = Colour::rgb(38, 28, 26);
/// The castle tower's shaft, batter and dressed stone: all on the warm grey anchor, which a
/// lighter tone than the trim would leave for tan or blue-grey.
const CASTLE_STONE: Colour = Colour::rgb(113, 95, 86);
const CASTLE_BASE: Colour = Colour::rgb(99, 81, 72);
const CASTLE_TRIM: Colour = Colour::rgb(143, 123, 114);
/// Cosine of half the 12-sided drum's face angle, the face apothem over its corner radius.
const DRUM_APOTHEM: f32 = 0.965_925_8;

/// A level 12-sided ring at height share `y`, corners at `mult` times half the box width,
/// turned so a flat face looks along `+z`.
fn drum_ring(bounds: Box3, mult: f32, y: f32) -> Vec<[f32; 3]> {
    (0..12)
        .map(|k| {
            let a = PI / 12.0 + k as f32 * PI / 6.0;
            let (s, c) = a.sin_cos();
            bounds.point_at([0.5 + 0.5 * mult * c, y, 0.5 + 0.5 * mult * s])
        })
        .collect()
}

/// The point `radial` (times half the width) along face angle `a`, `u` sideways, at height `y`.
fn face_point(bounds: Box3, a: f32, radial: f32, u: f32, y: f32) -> [f32; 3] {
    let (s, c) = a.sin_cos();
    bounds.point_at([
        0.5 + 0.5 * (radial * c - u * s),
        y,
        0.5 + f32::midpoint(radial * s, u * c),
    ])
}

/// A mark on the face at angle `a`: one quad on it at radius `r`, `u` half-width and heights
/// `y0..y1`, all in shares of half the width or of the height.
fn face_mark(bounds: Box3, a: f32, r: f32, u: f32, y0: f32, y1: f32) -> [[f32; 3]; 4] {
    [
        face_point(bounds, a, r, -u, y0),
        face_point(bounds, a, r, u, y0),
        face_point(bounds, a, r, u, y1),
        face_point(bounds, a, r, -u, y1),
    ]
}

/// Builds a round castle tower: a battered drum with a corbelled parapet and sunken floor,
/// merlons and arrow slits.
fn castle_tower(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    // The drum: one closed loft up the outside, over the rim and down to the sunken floor,
    // capped across that floor (the last station) so the top stays open over it.
    let stations: [[f32; 2]; 7] = [
        [0.0, 1.0],
        [0.16, 0.86],
        [0.76, 0.86],
        [0.82, 0.97],
        [0.88, 0.97],
        [0.88, 0.78],
        [0.74, 0.78],
    ];
    let rings: Vec<_> = stations
        .iter()
        .map(|&[y, r]| drum_ring(bounds, r, y))
        .collect();
    // Six side bands, then the foot and sunken-floor caps (10 triangles each).
    let bands = [
        (CASTLE_BASE, 24),
        (CASTLE_STONE, 24),
        (CASTLE_TRIM, 24),
        (CASTLE_TRIM, 24),
        (CASTLE_TRIM, 24),
        (CASTLE_STONE, 24),
        (CASTLE_BASE, 20),
    ];
    let drum = castle_loft(m, budget, &rings, &bands);
    // Six merlons on every other parapet face, their tops sloping down outward.
    let apothem = 0.97 * DRUM_APOTHEM;
    for k in 0..6 {
        let a = PI / 2.0 + k as f32 * PI / 3.0;
        let profile: [[f32; 2]; 4] = [[0.80, 0.88], [apothem, 0.88], [apothem, 0.96], [0.80, 1.0]];
        let rings: Vec<_> = [-0.15, 0.15]
            .iter()
            .map(|&u| {
                profile
                    .iter()
                    .map(|&[r, y]| face_point(bounds, a, r, u, y))
                    .collect::<Vec<_>>()
            })
            .collect();
        if let Ok(merlon) = Solid::loft(&rings, Caps::Both, SideShading::Faceted) {
            add_solid(m, budget, merlon, CASTLE_TRIM);
        }
    }
    if !drum {
        return;
    }
    // Painted arrow slits on four faces, alternating low and high, with a cross-bar each.
    let shaft_face = 0.86 * DRUM_APOTHEM;
    let slits: [(f32, f32, f32); 4] = [
        (PI / 2.0, 0.34, 0.46),
        (PI, 0.52, 0.64),
        (3.0 * PI / 2.0, 0.34, 0.46),
        (0.0, 0.52, 0.64),
    ];
    for &(a, y0, y1) in &slits {
        let (s, c) = a.sin_cos();
        let mid = f32::midpoint(y0, y1);
        for mark in [
            face_mark(bounds, a, shaft_face, 0.032, y0, y1),
            face_mark(bounds, a, shaft_face, 0.075, mid - 0.016, mid + 0.016),
        ] {
            paint(m, budget, &mark, [c, 0.0, s], CASTLE_SLIT);
        }
    }
}

/// How many repeats of about `pitch` metres fit along `length`, at least one.
fn stone_count(length: f32, pitch: f32) -> usize {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a wall is a few dozen metres long"
    )]
    {
        ((length / pitch).round() as usize).max(1)
    }
}

/// One flat-topped curtain-wall merlon between x fractions `fx` and z fractions `fz`, open at its
/// bottom inside the parapet strip at height fraction `fy_base`.
fn stone_merlon(bounds: Box3, [x0, x1]: [f32; 2], [z0, z1]: [f32; 2], fy_base: f32) -> Solid {
    let ring = |fy: f32| {
        [[x0, z0], [x1, z0], [x1, z1], [x0, z1]].map(|[fx, fz]| bounds.point_at([fx, fy, fz]))
    };
    let (low, top) = (ring(fy_base), ring(1.0));
    let [a, b, c, d] = low;
    let [e, f, g, h] = top;
    let mut merlon = facing(&top, [0.0, 1.0, 0.0]);
    for (side, normal) in [
        ([a, b, f, e], [0.0, 0.0, -1.0]),
        ([b, c, g, f], [1.0, 0.0, 0.0]),
        ([c, d, h, g], [0.0, 0.0, 1.0]),
        ([d, a, e, h], [-1.0, 0.0, 0.0]),
    ] {
        merlon.append(facing(&side, normal));
    }
    merlon
}

/// Builds a castle curtain-wall segment: a battered body, a walkway between two chamfered
/// parapet strips with merlons, and painted arrow slits on both long faces.
fn stone_wall(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let [length, _, _] = bounds.size();
    // The body: a loft from the full-depth foot, battering in to the shaft at 0.20 and up to
    // the walkway at 0.82, its top cap the walkway between the parapets.
    let rings = [
        level_ring(bounds, [0.0, 1.0], [0.0, 1.0], 0.0),
        level_ring(bounds, [0.0, 1.0], [0.12, 0.88], 0.20),
        level_ring(bounds, [0.0, 1.0], [0.12, 0.88], 0.82),
    ];
    // Eight foot triangles, eight shaft triangles, then the foot and walkway caps.
    let bands = [
        (CASTLE_BASE, 8),
        (CASTLE_STONE, 8),
        (CASTLE_BASE, 2),
        (CASTLE_STONE, 2),
    ];
    let body = castle_loft(m, budget, &rings, &bands);
    // One parapet strip flush along each long edge, extruded the full length so segments join
    // end to end.
    let yz = |fy: f32, fz: f32| {
        let p = bounds.point_at([0.0, fy, fz]);
        [p[1], p[2]]
    };
    let x_span = bounds.point_at([0.0, 0.0, 0.0])[0]..bounds.point_at([1.0, 0.0, 0.0])[0];
    for [z0, z1] in [[0.12, 0.22], [0.78, 0.88]] {
        let profile = [yz(0.82, z0), yz(0.90, z0), yz(0.90, z1), yz(0.82, z1)];
        if let Ok(profile) = Profile::poly(&profile)
            && let Ok(strip) = Solid::extrude(&profile, Axis::X, x_span.clone(), Caps::Both)
        {
            add_solid(m, budget, strip, CASTLE_TRIM);
        }
    }
    // Merlons evenly spaced along both strips, about one every 5 m, each half its pitch wide,
    // no bottom face.
    let merlons = stone_count(length, 5.0);
    let half_fx = 0.25 / merlons as f32;
    for k in 0..merlons {
        let centre = (k as f32 + 0.5) / merlons as f32;
        let fx = [centre - half_fx, centre + half_fx];
        for fz in [[0.12, 0.22], [0.78, 0.88]] {
            add_solid(m, budget, stone_merlon(bounds, fx, fz, 0.885), CASTLE_TRIM);
        }
    }
    if !body {
        return;
    }
    // Painted arrow slits on each long shaft face.
    let slits = stone_count(length, 7.0);
    let half_fx = 0.08 / length.max(f32::MIN_POSITIVE);
    for k in 0..slits {
        let centre = (k as f32 + 0.5) / slits as f32;
        for (fz, normal) in [(0.12, [0.0, 0.0, -1.0]), (0.88, [0.0, 0.0, 1.0])] {
            let ring = [
                [centre - half_fx, 0.40],
                [centre + half_fx, 0.40],
                [centre + half_fx, 0.52],
                [centre - half_fx, 0.52],
            ]
            .map(|[fx, fy]| bounds.point_at([fx, fy, fz]));
            paint(m, budget, &ring, normal, CASTLE_SLIT);
        }
    }
}

/// Adds a loft through `rings` painted band by band, `bands` counting faces in loft order.
fn castle_loft(
    m: &mut Model,
    budget: &mut Budget,
    rings: &[Vec<[f32; 3]>],
    bands: &[(Colour, usize)],
) -> bool {
    if let Ok(solid) = Solid::loft(rings, Caps::Both, SideShading::Faceted) {
        let mut colours: Vec<[u8; 3]> = Vec::new();
        for &(colour, count) in bands {
            colours.extend(std::iter::repeat_n(colour.0, count));
        }
        colours.resize(solid.faces.len(), CASTLE_STONE.0);
        colours.truncate(solid.faces.len());
        let mut child = Model::new();
        child.add_painted(solid, colours, Look::Flat);
        return m.try_add(budget, child);
    }
    false
}

/// One hip-roofed merlon from points `a, b, c, d, e, f`: outer bottom `a` to `b`, ridge `d` to
/// `c`, inner bottom `f` to `e`.
fn ring_merlon(pts: [[f32; 3]; 6], out: [f32; 3], along: [f32; 3]) -> Solid {
    let [a, b, c, d, e, f] = pts;
    let neg = |v: [f32; 3]| v.map(|x| -x);
    let mut merlon = facing(&[a, b, c, d], out);
    merlon.append(facing(&[f, e, c, d], neg(out)));
    merlon.append(facing(&[a, f, d], neg(along)));
    merlon.append(facing(&[b, c, e], along));
    merlon
}

/// Builds a whole castle from afar: a flat moat ring, a battered crenellated wall ring with
/// corner turrets, and the tallest gate block on `front`, its courtyard left empty.
fn castle_ring(bounds: Box3, front: Side, budget: &mut Budget, m: &mut Model) {
    let size = bounds.size();
    // The moat: one closed frame slab 0.08 m above the floor, its hole the empty courtyard.
    let inner = 0.09;
    let top = (0.08 / size[1].max(f32::MIN_POSITIVE)).min(0.05);
    let outer_xz = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
    let inner_xz = [
        [inner, inner],
        [1.0 - inner, inner],
        [1.0 - inner, 1.0 - inner],
        [inner, 1.0 - inner],
    ];
    let at = |xz: [f32; 2], y: f32| bounds.point_at([xz[0], y, xz[1]]);
    let edges = [
        (
            outer_xz[0],
            outer_xz[1],
            inner_xz[0],
            inner_xz[1],
            [0.0, 0.0, -1.0],
        ),
        (
            outer_xz[1],
            outer_xz[2],
            inner_xz[1],
            inner_xz[2],
            [1.0, 0.0, 0.0],
        ),
        (
            outer_xz[2],
            outer_xz[3],
            inner_xz[2],
            inner_xz[3],
            [0.0, 0.0, 1.0],
        ),
        (
            outer_xz[3],
            outer_xz[0],
            inner_xz[3],
            inner_xz[0],
            [-1.0, 0.0, 0.0],
        ),
    ];
    let mut moat = Solid::default();
    for (o0, o1, i0, i1, outward) in edges {
        moat.append(facing(
            &[at(o0, top), at(o1, top), at(i1, top), at(i0, top)],
            [0.0, 1.0, 0.0],
        ));
        moat.append(facing(
            &[at(o0, 0.0), at(o1, 0.0), at(i1, 0.0), at(i0, 0.0)],
            [0.0, -1.0, 0.0],
        ));
        moat.append(facing(
            &[at(o0, 0.0), at(o1, 0.0), at(o1, top), at(o0, top)],
            outward,
        ));
        moat.append(facing(
            &[at(i0, 0.0), at(i1, 0.0), at(i1, top), at(i0, top)],
            outward.map(|v| -v),
        ));
    }
    add_solid(m, budget, moat, swatch::WATER);
    m.ground(GroundKind::Water, |c| c == swatch::WATER.0);
    // The curtain ring: battered foot, shaft and walkway top, lofted per side.
    let bands: [(Colour, usize); 4] = [
        (CASTLE_BASE, 8),
        (CASTLE_STONE, 8),
        (CASTLE_BASE, 2),
        (CASTLE_TRIM, 2),
    ];
    let (wo, wi) = (0.135, 0.185);
    // Across-ranges per side, foot then shaft then top: the batter steps in, the walkway lips out.
    let low = ([wo - 0.01, wi + 0.01], [wo + 0.005, wi + 0.005], [wo, wi]);
    let high = (
        [1.0 - wi - 0.01, 1.0 - wo + 0.01],
        [1.0 - wi - 0.005, 1.0 - wo - 0.005],
        [1.0 - wi, 1.0 - wo],
    );
    let mut walls = true;
    for (foot, shaft, top_range) in [low, high] {
        let rings = [
            level_ring(bounds, [wo, 1.0 - wo], foot, 0.0),
            level_ring(bounds, [wo, 1.0 - wo], shaft, 0.14),
            level_ring(bounds, [wo, 1.0 - wo], top_range, 0.50),
        ];
        walls &= castle_loft(m, budget, &rings, &bands);
    }
    for (foot, shaft, top_range) in [low, high] {
        let rings = [
            level_ring(bounds, foot, [wi, 1.0 - wi], 0.0),
            level_ring(bounds, shaft, [wi, 1.0 - wi], 0.14),
            level_ring(bounds, top_range, [wi, 1.0 - wi], 0.50),
        ];
        walls &= castle_loft(m, budget, &rings, &bands);
    }
    // The gate block: the tallest piece, reaching the full box height on `front`.
    let (gx, gz): ([f32; 2], [f32; 2]) = match front {
        Side::S => ([0.41, 0.59], [0.105, 0.195]),
        Side::N => ([0.41, 0.59], [0.805, 0.895]),
        Side::E => ([0.805, 0.895], [0.41, 0.59]),
        Side::W => ([0.105, 0.195], [0.41, 0.59]),
    };
    let pad = 0.01;
    let gate_rings = [
        level_ring(
            bounds,
            [gx[0] - pad, gx[1] + pad],
            [gz[0] - pad, gz[1] + pad],
            0.0,
        ),
        level_ring(bounds, gx, gz, 0.55),
        level_ring(
            bounds,
            [gx[0] + pad, gx[1] - pad],
            [gz[0] + pad, gz[1] - pad],
            1.0,
        ),
    ];
    let gate = castle_loft(m, budget, &gate_rings, &bands);
    // Square corner turrets: battered shaft, corbelled rim and a pyramid cap.
    for &[cx, cz] in &[[0.16, 0.16], [0.84, 0.16], [0.16, 0.84], [0.84, 0.84]] {
        let square = |half: f32, y: f32| {
            level_ring(bounds, [cx - half, cx + half], [cz - half, cz + half], y)
        };
        let rings = [square(0.052, 0.0), square(0.045, 0.52), square(0.050, 0.60)];
        castle_loft(m, budget, &rings, &bands);
        let roof = prism(PrismSpec {
            sides: 4,
            top_radius: 0.0,
            phase_radians: PI / 4.0,
            side_shading: SideShading::Faceted,
            bottom_cap: BottomCap::Capped,
        })
        .fit(
            bounds.point_at([cx - 0.052, 0.60, cz - 0.052]),
            bounds.point_at([cx + 0.052, 0.71, cz + 0.052]),
        );
        add_solid(m, budget, roof, CASTLE_BASE);
    }
    // Merlons evenly spaced on each side, skipping any the gate block covers.
    let slot = |k: usize, lo: f32, hi: f32| lo + (hi - lo) * (k as f32 + 0.5) / 4.0;
    let p = |fx: f32, fy: f32, fz: f32| bounds.point_at([fx, fy, fz]);
    for k in 0..4 {
        let cx = slot(k, wo, 1.0 - wo);
        if !(front == Side::S && (cx - 0.5).abs() < 0.12) {
            let (x0, x1) = (cx - 0.028, cx + 0.028);
            add_solid(
                m,
                budget,
                ring_merlon(
                    [
                        p(x0, 0.48, wo),
                        p(x1, 0.48, wo),
                        p(x1, 0.585, 0.16),
                        p(x0, 0.585, 0.16),
                        p(x1, 0.48, wi),
                        p(x0, 0.48, wi),
                    ],
                    [0.0, 0.0, -1.0],
                    [1.0, 0.0, 0.0],
                ),
                CASTLE_TRIM,
            );
        }
        if !(front == Side::N && (cx - 0.5).abs() < 0.12) {
            let (x0, x1) = (cx - 0.028, cx + 0.028);
            add_solid(
                m,
                budget,
                ring_merlon(
                    [
                        p(x0, 0.48, 1.0 - wo),
                        p(x1, 0.48, 1.0 - wo),
                        p(x1, 0.585, 0.84),
                        p(x0, 0.585, 0.84),
                        p(x1, 0.48, 1.0 - wi),
                        p(x0, 0.48, 1.0 - wi),
                    ],
                    [0.0, 0.0, 1.0],
                    [1.0, 0.0, 0.0],
                ),
                CASTLE_TRIM,
            );
        }
        let cz = slot(k, wi, 1.0 - wi);
        if !(front == Side::W && (cz - 0.5).abs() < 0.12) {
            let (z0, z1) = (cz - 0.028, cz + 0.028);
            add_solid(
                m,
                budget,
                ring_merlon(
                    [
                        p(wo, 0.48, z0),
                        p(wo, 0.48, z1),
                        p(0.16, 0.585, z1),
                        p(0.16, 0.585, z0),
                        p(wi, 0.48, z1),
                        p(wi, 0.48, z0),
                    ],
                    [-1.0, 0.0, 0.0],
                    [0.0, 0.0, 1.0],
                ),
                CASTLE_TRIM,
            );
        }
        if !(front == Side::E && (cz - 0.5).abs() < 0.12) {
            let (z0, z1) = (cz - 0.028, cz + 0.028);
            add_solid(
                m,
                budget,
                ring_merlon(
                    [
                        p(1.0 - wo, 0.48, z0),
                        p(1.0 - wo, 0.48, z1),
                        p(0.84, 0.585, z1),
                        p(0.84, 0.585, z0),
                        p(1.0 - wi, 0.48, z1),
                        p(1.0 - wi, 0.48, z0),
                    ],
                    [1.0, 0.0, 0.0],
                    [0.0, 0.0, 1.0],
                ),
                CASTLE_TRIM,
            );
        }
    }
    // The painted dark arched gateway, on the gate's outer face, following that face's batter
    // up to the gate's shaft.
    let (foot_out, shaft_out): (f32, f32) = match front {
        Side::S => (gz[0] - pad, gz[0]),
        Side::N => (gz[1] + pad, gz[1]),
        Side::E => (gx[1] + pad, gx[1]),
        Side::W => (gx[0] - pad, gx[0]),
    };
    let across_at = |y: f32| foot_out + (shaft_out - foot_out) * (y / 0.55).min(1.0);
    let arch_point = |dx: f32, y: f32| match front {
        Side::S | Side::N => p(0.5 + dx, y, across_at(y)),
        Side::E | Side::W => p(across_at(y), y, 0.5 + dx),
    };
    let (half_w, spring, rise) = (0.045, 0.20, 0.16);
    let mut arch = vec![
        arch_point(-half_w, 0.0),
        arch_point(half_w, 0.0),
        arch_point(half_w, spring),
    ];
    for k in 1..4 {
        let (s, c) = (PI * k as f32 / 4.0).sin_cos();
        arch.push(arch_point(half_w * c, spring + rise * s));
    }
    arch.push(arch_point(-half_w, spring));
    if gate {
        paint(m, budget, &arch, front.dir(), CASTLE_SLIT);
    }
    if !walls {
        return;
    }
    // Painted arrow slits, two on each wall's outer shaft face, which leans out as it rises.
    let lean = |y: f32| 0.005 * (1.0 - (y - 0.14) / 0.36);
    let (low_y, high_y) = (0.27, 0.37);
    let (near, far) = (wo + lean(low_y), wo + lean(high_y));
    for t in [0.30, 0.70] {
        let u = wo + (1.0 - 2.0 * wo) * t;
        let v = wi + (1.0 - 2.0 * wi) * t;
        let (u0, u1) = (u - 0.008, u + 0.008);
        let (v0, v1) = (v - 0.008, v + 0.008);
        for (ring, normal) in [
            (
                [
                    p(u0, low_y, near),
                    p(u1, low_y, near),
                    p(u1, high_y, far),
                    p(u0, high_y, far),
                ],
                [0.0, 0.0, -1.0],
            ),
            (
                [
                    p(u0, low_y, 1.0 - near),
                    p(u1, low_y, 1.0 - near),
                    p(u1, high_y, 1.0 - far),
                    p(u0, high_y, 1.0 - far),
                ],
                [0.0, 0.0, 1.0],
            ),
            (
                [
                    p(near, low_y, v0),
                    p(near, low_y, v1),
                    p(far, high_y, v1),
                    p(far, high_y, v0),
                ],
                [-1.0, 0.0, 0.0],
            ),
            (
                [
                    p(1.0 - near, low_y, v0),
                    p(1.0 - near, low_y, v1),
                    p(1.0 - far, high_y, v1),
                    p(1.0 - far, high_y, v0),
                ],
                [1.0, 0.0, 0.0],
            ),
        ] {
            paint(m, budget, &ring, normal, CASTLE_SLIT);
        }
    }
}

/// Extrudes the (x, y) fraction outline `points` between z fractions `za` and `zb`.
fn add_gable(
    m: &mut Model,
    budget: &mut Budget,
    bounds: Box3,
    points: &[[f32; 2]],
    za: f32,
    zb: f32,
    colour: Colour,
) {
    if let Some(solid) = Solid::plate(bounds, Axis::Z, points, [za, zb]) {
        add_solid(m, budget, solid, colour);
    }
}

/// Builds a ruined arch wall with a round-headed doorway, a stepped return and rubble.
fn ruin_arch(bounds: Box3, detail: Detail, budget: &mut Budget, m: &mut Model) {
    let Ok(sub) = Box3::from_min_max(
        bounds.point_at([0.0, 0.0, 0.0]),
        bounds.point_at([0.25, 1.0, 1.0]),
    ) else {
        return;
    };
    let spec = Arcade {
        openings: 1,
        opening_share: 0.55,
        spring: 0.70,
        head: Head::Round,
        sill: 0.0,
    };
    let wall = arcade(sub, Axis::Z, spec, detail, ARCH_WALL);
    m.try_add(budget, wall);
    add_box(
        m,
        budget,
        bounds,
        [0.25, 0.0, 0.0],
        [0.625, 0.55, 0.18],
        ARCH_WALL,
    );
    add_box(
        m,
        budget,
        bounds,
        [0.625, 0.0, 0.0],
        [1.0, 0.35, 0.18],
        ARCH_WALL,
    );
    let rubble = [[0.55, 0.45], [0.70, 0.70], [0.45, 0.85]];
    for &[cx, cz] in &rubble {
        add_box(
            m,
            budget,
            bounds,
            [cx - 0.05, 0.0, cz - 0.05],
            [cx + 0.05, 0.06, cz + 0.05],
            RUBBLE,
        );
    }
}

/// Two charred roof beams fallen across the z-long shell, drawn over it.
fn fallen_beams(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let half = 0.025 * bounds.height();
    let beam =
        |a: [f32; 3], b: [f32; 3]| strut(bounds.point_at(a), bounds.point_at(b), half, CHARRED);
    let mut child = beam([0.40, 0.74, 0.14], [0.77, 0.635, 0.52]);
    child.push(beam([0.235, 0.64, 0.46], [0.70, 0.055, 0.72]));
    m.try_add(budget, child);
}

/// The four corners of the level rectangle over box fractions `x` and `z` at fraction `y`.
fn level_ring(bounds: Box3, x: [f32; 2], z: [f32; 2], y: f32) -> Vec<[f32; 3]> {
    [[x[0], z[0]], [x[1], z[0]], [x[1], z[1]], [x[0], z[1]]]
        .iter()
        .map(|&[fx, fz]| bounds.point_at([fx, y, fz]))
        .collect()
}

/// Adds the closed loft through `rings` when `budget` can pay it.
fn add_loft(m: &mut Model, budget: &mut Budget, rings: &[Vec<[f32; 3]>], colour: Colour) -> bool {
    Solid::loft(rings, Caps::Both, SideShading::Faceted)
        .is_ok_and(|solid| m.try_add_solid(budget, solid, colour, Look::Flat))
}

/// A squat pyramid frustum over box fractions `lo` to `hi` with no floor.
fn heap(bounds: Box3, lo: [f32; 3], hi: [f32; 3], phase: f32) -> Solid {
    prism(PrismSpec {
        sides: 5,
        top_radius: 0.6,
        phase_radians: phase,
        side_shading: SideShading::Faceted,
        bottom_cap: BottomCap::Open,
    })
    .fit(bounds.point_at(lo), bounds.point_at(hi))
}

/// Builds a fallen house's chimney: a brick breast with a `+z` fireplace, its shoulders and
/// stack, on a scorched pad with stepped heaps and loose bricks.
fn ruin_chimney(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    // Breast, shoulders and stack.
    let breast = add_loft(
        m,
        budget,
        &[
            level_ring(bounds, [0.24, 0.56], [0.25, 0.60], 0.0),
            level_ring(bounds, [0.24, 0.56], [0.25, 0.60], 0.27),
            level_ring(bounds, [0.33, 0.47], [0.28, 0.56], 0.38),
            level_ring(bounds, [0.34, 0.46], [0.29, 0.55], 0.90),
        ],
        RUIN_BRICK,
    );
    let pad = prism(PrismSpec {
        sides: 8,
        top_radius: 0.94,
        phase_radians: PI / 8.0,
        side_shading: SideShading::Faceted,
        bottom_cap: BottomCap::Open,
    })
    .fit(
        bounds.point_at([0.0, 0.0, 0.0]),
        bounds.point_at([1.0, 0.02, 1.0]),
    );
    add_solid(m, budget, pad, SCORCHED);
    m.ground(GroundKind::Sand, |c| c == SCORCHED.0);
    // The broken crown, its top tilted down towards `+x`.
    let (x0, x1) = (0.31, 0.49);
    let top_y = |x: f32| 1.0 - 0.05 * (x - x0) / (x1 - x0);
    let top = [[x0, 0.25], [x1, 0.25], [x1, 0.59], [x0, 0.59]]
        .iter()
        .map(|&[x, z]| bounds.point_at([x, top_y(x), z]))
        .collect();
    let crown = add_loft(
        m,
        budget,
        &[
            level_ring(bounds, [0.345, 0.455], [0.30, 0.54], 0.87),
            level_ring(bounds, [x0, x1], [0.25, 0.59], 0.91),
            top,
        ],
        RUIN_BRICK,
    );
    let flue = [[0.345, 0.30], [0.455, 0.30], [0.455, 0.54], [0.345, 0.54]]
        .map(|[x, z]| bounds.point_at([x, top_y(x), z]));
    if crown {
        paint(m, budget, &flue, [0.0, 1.0, 0.0], FIREPLACE);
    }
    let mouth = [[0.32, 0.05], [0.48, 0.05], [0.48, 0.21], [0.32, 0.21]]
        .map(|[x, y]| bounds.point_at([x, y, 0.60]));
    if breast {
        paint(m, budget, &mouth, [0.0, 0.0, 1.0], FIREPLACE);
    }
    let mut jambs = Model::new();
    for [x0, x1] in [[0.28, 0.32], [0.48, 0.52]] {
        if let Some(jamb) = bounds
            .part([x0, 0.02, 0.60], [x1, 0.21, 0.66])
            .map(Solid::box_)
        {
            jambs.add(jamb, RUIN_BRICK, Look::Flat);
        }
    }
    m.try_add(budget, jambs);
    let lintel = [[0.26, 0.21], [0.54, 0.21], [0.52, 0.26], [0.28, 0.26]];
    add_gable(m, budget, bounds, &lintel, 0.60, 0.68, CHIMNEY_COURSE);
    let mut heaps = Model::new();
    for (lo, hi, phase, colour) in [
        ([0.05, 0.0, 0.22], [0.24, 0.17, 0.62], 0.0, RUIN_BRICK),
        ([0.02, 0.0, 0.36], [0.16, 0.09, 0.72], 0.5, RUBBLE),
        ([0.56, 0.0, 0.24], [0.76, 0.13, 0.64], 0.9, RUIN_BRICK),
        ([0.72, 0.0, 0.34], [0.92, 0.07, 0.74], 1.3, RUBBLE),
    ] {
        heaps.add(heap(bounds, lo, hi, phase), colour, Look::Flat);
    }
    m.try_add(budget, heaps);
    let mut courses = Model::new();
    for y in [0.52, 0.70] {
        if let Some(course) = bounds
            .part([0.32, y, 0.27], [0.48, y + 0.02, 0.57])
            .map(Solid::box_)
        {
            courses.add(course, CHIMNEY_COURSE, Look::Flat);
        }
    }
    m.try_add(budget, courses);
    let [width, height, _] = bounds.size();
    let mut bricks = Model::new();
    for ([x, z], yaw) in [
        ([0.34, 0.80], 20.0),
        ([0.62, 0.88], 65.0),
        ([0.84, 0.20], 110.0),
    ] {
        let brick = Solid::cuboid(0.06 * width, 0.03 * height, 0.03 * width)
            .yaw_deg(yaw)
            .at(bounds.point_at([x, 0.02, z]));
        bricks.add(brick, RUIN_BRICK, Look::Flat);
    }
    m.try_add(budget, bricks);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{CheckOpts, check_recipe, check_rows, corners_in, recipe_case, toml_row};
    use stunt_core::world::OpenModelMesh;

    #[test]
    fn the_ruin_wall_is_tall_only_toward_plus_x_and_minus_z() {
        let size = [9.0, 9.0, 9.0];
        let site = Site {
            size,
            seed: 0,
            budget: 1000,
        };
        let row = toml_row(r#"{ kind = "ruin_wall" }"#);
        let mesh = build_row("wall", row, &site).expect("ruin wall builds");
        let high: Vec<[f32; 3]> = mesh
            .triangles
            .iter()
            .flat_map(|(t, _)| t.iter().copied())
            .filter(|p| p[1] > 0.95 * size[1])
            .collect();
        assert!(!high.is_empty());
        assert!(high.iter().all(|p| p[0] > 0.0 && p[2] < 0.0), "{high:?}");
    }

    #[test]
    fn wall_fills_its_box_within_its_budget() {
        let cases = [
            recipe_case("backdrop", r#"{ kind = "backdrop" }"#),
            recipe_case("flat-olive", r#"{ kind = "flat", style = "olive" }"#),
            recipe_case("flat-brick", r#"{ kind = "flat", style = "brick" }"#),
            recipe_case("mural-stage", r#"{ kind = "mural_stage" }"#),
        ];
        check_recipe::<Wall>(
            &cases,
            &[
                (26, 0),
                (20, 1),
                (100, 2000),
                (2500, 1),
                (30, 1),
                (4, 0),
                (123, 0),
            ],
            CheckOpts {
                fit: Wall::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    /// A site of `size` with a large budget and seed zero.
    fn site(size: [f32; 3]) -> Site {
        Site {
            size,
            seed: 0,
            budget: 2000,
        }
    }

    /// The mesh of `params` built directly into its box.
    fn mesh(params: &Params, site: &Site) -> OpenModelMesh {
        let mut m = Model::new();
        Wall::build(params, site, &mut m);
        m.finish_with(site.size, Wall::FIT)
    }

    #[test]
    fn a_flat_needs_a_style_and_nothing_else_takes_one() {
        for good in [
            r#"{ kind = "flat", style = "olive" }"#,
            r#"{ kind = "flat", style = "brick" }"#,
            r#"{ kind = "backdrop" }"#,
            r#"{ kind = "mural_stage" }"#,
        ] {
            check_row("wall", toml_row(good)).unwrap_or_else(|err| panic!("{good}: {err}"));
        }
        for bad in [
            r#"{ kind = "flat" }"#,
            r#"{ kind = "backdrop", style = "brick" }"#,
            r#"{ kind = "mural_stage", style = "olive" }"#,
            r#"{ kind = "flat", style = "tan" }"#,
        ] {
            let err = check_row("wall", toml_row(bad)).expect_err(bad);
            assert!(err.to_string().contains("wall"), "{bad}: {err}");
            assert!(err.to_string().contains("style"), "{bad}: {err}");
        }
    }

    /// The z extent of `mesh`'s corners whose colour is `colour`.
    fn colour_z(mesh: &OpenModelMesh, colour: Colour) -> Vec<f32> {
        let mut out = Vec::new();
        for (index, (corners, _)) in mesh.triangles.iter().enumerate() {
            let Some(colours) = mesh.corner_colours.get(index) else {
                continue;
            };
            if colours.contains(&colour.0) {
                out.extend(corners.iter().map(|p| p[2]));
            }
        }
        out
    }

    /// The normalised z fraction of a world z in a box `depth` deep centred on zero.
    fn z_fraction(z: f32, depth: f32) -> f32 {
        (z + depth / 2.0) / depth
    }

    #[test]
    fn the_backdrop_paints_its_scene_in_front_of_its_frame() {
        let size = [12.0, 4.68, 0.1];
        let params = Params {
            kind: Kind::Backdrop,
            style: None,
            features: Vec::new(),
            front: None,
        };
        let mesh = mesh(&params, &site(size));
        let depth = size[2];
        for colour in [PEAK, BAND, CAP] {
            let zs = colour_z(&mesh, colour);
            assert!(!zs.is_empty(), "scene colour {colour:?} present");
            for z in zs {
                let f = z_fraction(z, depth);
                assert!(f >= 1.0 - 1e-3, "scene z fraction {f} behind the front");
            }
        }
        for z in colour_z(&mesh, SKY) {
            let f = z_fraction(z, depth);
            assert!(f >= 0.4 - 1e-4, "sky z fraction {f} inside the frame");
        }
        let frame = colour_z(&mesh, FRAME);
        assert!(!frame.is_empty(), "frame present");
        for z in frame {
            let f = z_fraction(z, depth);
            assert!(f <= 0.4 + 1e-4, "frame z fraction {f} past 0.4");
        }
    }

    #[test]
    fn portal_houses_and_ruin_shells_reach_the_top_of_their_boxes() {
        let portal = [16.0, 32.5, 16.0];
        let lawn = r#"{ kind = "ruin_shell", features = ["lawn"] }"#;
        let bare = r#"{ kind = "ruin_shell", style = "brown" }"#;
        for (row, size, budget) in [
            (r#"{ kind = "portal_house" }"#, portal, 650),
            (r#"{ kind = "portal_house" }"#, portal, 320),
            (r#"{ kind = "portal_house" }"#, portal, 200),
            (lawn, [4.4, 2.44, 5.86], 1370),
            (bare, [3.9, 2.44, 2.92], 1250),
        ] {
            let site = Site {
                size,
                seed: 0,
                budget,
            };
            let mesh = build_row(Wall::NAME, toml_row(row), &site).expect("the row builds");
            let top = mesh
                .triangles
                .iter()
                .flat_map(|(t, _)| t.iter())
                .fold(0.0f32, |top, p| top.max(p[1]));
            assert!(
                (top - size[1]).abs() < 1e-3,
                "{row} at {budget}: top {top} of {}",
                size[1]
            );
        }
    }

    #[test]
    fn slits_and_scenery_are_decals() {
        for (row, colour) in [
            (r#"{ kind = "backdrop" }"#, PEAK),
            (r#"{ kind = "mural_stage" }"#, SKY),
            (r#"{ kind = "stone" }"#, CASTLE_SLIT),
            (r#"{ kind = "castle_tower" }"#, CASTLE_SLIT),
            (r#"{ kind = "castle_ring" }"#, CASTLE_SLIT),
            (r#"{ kind = "jersey_barrier" }"#, BARRIER_DARK),
            (r#"{ kind = "ruin_chimney" }"#, FIREPLACE),
        ] {
            let params: Params = toml_row(row).try_into().expect("params");
            let mesh = mesh(&params, &site([12.0, 6.0, 12.0]));
            let faces = mesh.triangles.len() - mesh.decals;
            let painted: Vec<usize> = mesh
                .corner_colours
                .iter()
                .enumerate()
                .filter(|(_, c)| c.contains(&colour.0))
                .map(|(i, _)| i)
                .collect();
            assert!(!painted.is_empty(), "{row}: no mark");
            assert!(
                painted.iter().all(|&i| i >= faces),
                "{row}: a mark is a solid"
            );
        }
    }

    #[test]
    fn the_stage_wall_is_tall_at_the_back_only() {
        let size = [4.0, 4.0, 4.0];
        let params = Params {
            kind: Kind::MuralStage,
            style: None,
            features: Vec::new(),
            front: None,
        };
        let mesh = mesh(&params, &site(size));
        let height = size[1];
        let depth = size[2];
        let mut tall = 0;
        for (corners, _) in &mesh.triangles {
            for p in corners {
                let y = p[1] / height;
                if y > 0.9 {
                    tall += 1;
                    let z = z_fraction(p[2], depth);
                    assert!(z <= 0.15, "tall corner at y {y} has z {z}");
                }
            }
        }
        assert!(tall > 0, "the stage wall rises above 0.9");
    }

    #[test]
    fn each_new_kind_is_x_long() {
        let cases = [
            (Kind::Backdrop, None),
            (Kind::Flat, Some(Style::Olive)),
            (Kind::MuralStage, None),
        ];
        let site = site([16.0, 6.0, 4.0]);
        for (kind, style) in cases {
            let params = Params {
                kind,
                style,
                features: Vec::new(),
                front: None,
            };
            let mut m = Model::new();
            Wall::build(&params, &site, &mut m);
            let bounds = m.bounds().expect("geometry");
            assert!(
                bounds.width() > bounds.length(),
                "{kind:?}: width {} is not longer than depth {}",
                bounds.width(),
                bounds.length()
            );
        }
    }

    #[test]
    fn ruins_fill_their_box_within_budget() {
        // Their rows' boxes: a made-up box buys nothing that stands on the floor at the floor
        // budget.
        check_rows::<Wall>(
            &[
                (
                    recipe_case(
                        "ruin-shell-lawn",
                        r#"{ kind = "ruin_shell", features = ["lawn"] }"#,
                    ),
                    &[
                        ([1.96, 1.83, 2.92], (132, 0)),
                        ([4.4, 2.44, 5.86], (137, 0)),
                    ],
                ),
                (
                    recipe_case(
                        "ruin-shell-beams",
                        r#"{ kind = "ruin_shell", style = "dark", features = ["beams"] }"#,
                    ),
                    &[([3.26, 3.05, 2.44], (120, 0))],
                ),
                (
                    recipe_case(
                        "ruin-shell-brown",
                        r#"{ kind = "ruin_shell", style = "brown" }"#,
                    ),
                    &[([3.9, 2.44, 2.92], (125, 0))],
                ),
                (
                    recipe_case("ruin-arch", r#"{ kind = "ruin_arch" }"#),
                    &[([0.75, 1.2, 1.35], (50, 0))],
                ),
                (
                    recipe_case("ruin-chimney", r#"{ kind = "ruin_chimney" }"#),
                    &[([2.7, 2.5, 1.25], (88, 0))],
                ),
                (
                    recipe_case("ruin-wall", r#"{ kind = "ruin_wall" }"#),
                    &[([1.96, 1.96, 2.2], (73, 0))],
                ),
                (
                    recipe_case("portal-house", r#"{ kind = "portal_house" }"#),
                    &[
                        ([16.0, 32.5, 16.0], (65, 1)),
                        ([16.0, 32.5, 16.0], (32, 0)),
                        ([16.0, 32.5, 16.0], (16, 0)),
                    ],
                ),
            ],
            CheckOpts {
                fit: Wall::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn jersey_barrier_fills_its_box_within_budget() {
        let cases = [recipe_case(
            "jersey-barrier",
            r#"{ kind = "jersey_barrier" }"#,
        )];
        check_recipe::<Wall>(
            &cases,
            &[(38, 0)],
            CheckOpts {
                fit: Wall::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn the_jersey_barrier_at_its_row_budget_draws_all_its_triangles() {
        let params = Params {
            kind: Kind::JerseyBarrier,
            style: None,
            features: Vec::new(),
            front: None,
        };
        let size = [1.28, 0.48, 0.36];
        let at = |budget| {
            mesh(
                &params,
                &Site {
                    size,
                    seed: 0,
                    budget,
                },
            )
        };
        let row = at(380);
        let huge = at(100_000);
        assert_eq!(
            row.triangles.len(),
            huge.triangles.len(),
            "row budget draws {} of {} triangles",
            row.triangles.len(),
            huge.triangles.len()
        );
        assert!(
            row.triangles.len() <= 170,
            "over the 170-triangle bound: {}",
            row.triangles.len()
        );
    }

    #[test]
    fn the_jersey_barrier_paddles_have_gaps_between_them() {
        let params = Params {
            kind: Kind::JerseyBarrier,
            style: None,
            features: Vec::new(),
            front: None,
        };
        let size = [1.28, 0.48, 0.36];
        let mesh = exact_mesh(
            &params,
            &Site {
                size,
                seed: 0,
                budget: 380,
            },
        );
        let bounds = Box3::from_size(size).expect("a valid box");
        let mut green = 0;
        for (index, (corners, _)) in mesh.triangles.iter().enumerate() {
            let Some(colours) = mesh.corner_colours.get(index) else {
                continue;
            };
            if !colours.contains(&swatch::GREEN.0) {
                continue;
            }
            green += 1;
            let xs: Vec<f32> = corners.iter().map(|&p| fraction(p, bounds, 0)).collect();
            let span = xs.iter().copied().fold(f32::MIN, f32::max)
                - xs.iter().copied().fold(f32::MAX, f32::min);
            assert!(
                span <= 0.038 + 1e-3,
                "green triangle spans x {span} from one paddle to the next: {corners:?}"
            );
        }
        assert!(green > 0, "the paddles are present");
    }

    #[test]
    fn castle_tower_fills_its_box_within_budget() {
        let cases = [
            recipe_case("castle-tower-0x031b", r#"{ kind = "castle_tower" }"#),
            recipe_case("castle-tower-0x0282", r#"{ kind = "castle_tower" }"#),
        ];
        check_recipe::<Wall>(
            &cases,
            &[(341, 7), (54, 7)],
            CheckOpts {
                fit: Wall::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn the_castle_tower_at_its_row_budget_draws_all_its_triangles() {
        let params: Params = toml_row(r#"{ kind = "castle_tower" }"#)
            .try_into()
            .expect("params");
        let size = [12.0, 12.4, 12.0];
        let at = |budget| {
            mesh(
                &params,
                &Site {
                    size,
                    seed: 795,
                    budget,
                },
            )
        };
        let row = at(budget(54, 7));
        let huge = at(100_000);
        assert_eq!(
            row.triangles.len(),
            huge.triangles.len(),
            "row budget draws {} of {} triangles",
            row.triangles.len(),
            huge.triangles.len()
        );
        assert!(
            row.triangles.len() <= budget(54, 7) as usize,
            "over the row budget"
        );
        assert!(
            row.triangles.len() <= 260,
            "over the 260-triangle bound: {}",
            row.triangles.len()
        );
    }

    #[test]
    fn the_castle_tower_top_is_open() {
        let size = [12.0, 12.4, 12.0];
        let params: Params = toml_row(r#"{ kind = "castle_tower" }"#)
            .try_into()
            .expect("params");
        let mesh = exact_mesh(
            &params,
            &Site {
                size,
                seed: 795,
                budget: budget(54, 7),
            },
        );
        let mut top = f32::NEG_INFINITY;
        for &(corners, _) in &mesh.triangles {
            let [[x0, y0, z0], [x1, y1, z1], [x2, y2, z2]] = corners;
            let d = (x1 - x0) * (z2 - z0) - (x2 - x0) * (z1 - z0);
            // A face seen edge-on from above covers no area.
            if d.abs() <= 1e-6 {
                continue;
            }
            // Barycentric weights of the centre (0, 0) in xz: 1-u-v, u and v.
            let u = (-x0 * (z2 - z0) + (x2 - x0) * z0) / d;
            let v = ((x1 - x0) * (-z0) + x0 * (z1 - z0)) / d;
            if u >= -1e-4 && v >= -1e-4 && u + v <= 1.0 + 1e-4 {
                top = top.max(y0 + u * (y1 - y0) + v * (y2 - y0));
            }
        }
        assert!(
            (top - 0.74 * size[1]).abs() < 1e-3,
            "the highest surface over the centre is {top}, not the sunken floor"
        );
    }

    #[test]
    fn stone_wall_fills_its_box_within_budget() {
        check_rows::<Wall>(
            &[(
                recipe_case("stone", r#"{ kind = "stone" }"#),
                &[
                    ([20.0, 9.0, 4.0], (18, 2)),
                    ([20.0, 9.0, 4.0], (6, 0)),
                    ([30.0, 9.0, 4.0], (18, 2)),
                    ([4.0, 9.0, 32.0], (18, 2)),
                ],
            )],
            CheckOpts {
                fit: Wall::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn the_stone_wall_at_200_triangles_draws_all_its_triangles() {
        let params: Params = toml_row(r#"{ kind = "stone" }"#)
            .try_into()
            .expect("params");
        for size in [[20.0, 9.0, 4.0], [30.0, 9.0, 4.0], [4.0, 9.0, 32.0]] {
            let at = |budget| {
                mesh(
                    &params,
                    &Site {
                        size,
                        seed: 0,
                        budget,
                    },
                )
            };
            let row = at(200);
            let huge = at(100_000);
            assert_eq!(
                row.triangles.len(),
                huge.triangles.len(),
                "{size:?}: 200 triangles draws {} of {} triangles",
                row.triangles.len(),
                huge.triangles.len()
            );
            assert!(
                row.triangles.len() <= 200,
                "{size:?} over the 200-triangle bound: {}",
                row.triangles.len()
            );
        }
    }

    #[test]
    fn the_stone_walkway_sits_below_both_parapets() {
        let params: Params = toml_row(r#"{ kind = "stone" }"#)
            .try_into()
            .expect("params");
        for (size, edges) in [
            ([30.0, 9.0, 4.0], [[0.0, -1.36], [0.0, 1.36]]),
            ([4.0, 9.0, 32.0], [[-1.36, 0.0], [1.36, 0.0]]),
        ] {
            let mesh = mesh(
                &params,
                &Site {
                    size,
                    seed: 0,
                    budget: 200,
                },
            );
            let top_at = |x: f32, z: f32| {
                let origin = [x, size[1] + 1.0, z];
                mesh.triangles
                    .iter()
                    .filter_map(|(t, _)| ray_triangle(origin, [0.0, -1.0, 0.0], *t))
                    .min_by(f32::total_cmp)
                    .map(|d| origin[1] - d)
            };
            let walkway = top_at(0.0, 0.0).expect("a surface over the middle");
            assert!(
                (walkway - 0.82 * size[1]).abs() < 0.01,
                "{size:?}: the middle top is {walkway}, not the walkway at 0.82"
            );
            for [x, z] in edges {
                let parapet = top_at(x, z).unwrap_or_else(|| panic!("a surface at {x}, {z}"));
                assert!(
                    parapet > walkway + 0.05,
                    "{size:?}: parapet at {x}, {z} is {parapet}, not above the walkway {walkway}"
                );
            }
        }
    }

    #[test]
    fn an_x_long_shell_turns_its_gables_to_the_x_ends() {
        let size = [10.0, 4.0, 6.0];
        let site = Site {
            size,
            seed: 0,
            budget: 2500,
        };
        let mut m = Model::new();
        Wall::build(
            &Params {
                kind: Kind::RuinShell,
                style: None,
                features: Vec::new(),
                front: None,
            },
            &site,
            &mut m,
        );
        let mesh = m.finish_with(size, Wall::FIT);
        let apex = mesh
            .triangles
            .iter()
            .flat_map(|(corners, _)| corners.iter())
            .fold(
                [0.0f32; 3],
                |best, p| if p[1] > best[1] { *p } else { best },
            );
        assert!(
            apex[0].abs() > 0.25 * size[0],
            "the gable apex {apex:?} stands at an x end"
        );
    }

    #[test]
    fn ruin_params_are_checked() {
        for bad in [
            r#"{ kind = "ruin_arch", features = ["lawn"] }"#,
            r#"{ kind = "ruin_arch", features = ["beams"] }"#,
            r#"{ kind = "flat", style = "dark" }"#,
            r#"{ kind = "ruin_shell", style = "olive" }"#,
            r#"{ kind = "jersey_barrier", style = "olive" }"#,
            r#"{ kind = "jersey_barrier", features = ["lawn"] }"#,
        ] {
            let err = check_row("wall", toml_row(bad)).expect_err(bad);
            assert!(err.to_string().contains("wall"), "{bad}: {err}");
        }
    }

    /// The mesh of `params` built directly into its box, unstretched.
    fn exact_mesh(params: &Params, site: &Site) -> OpenModelMesh {
        let mut m = Model::new();
        Wall::build(params, site, &mut m);
        m.finish_with(site.size, FitMode::Exact)
    }

    /// The fraction of `p[axis]` across `bounds`.
    fn fraction(p: [f32; 3], bounds: Box3, axis: usize) -> f32 {
        (p[axis] - bounds.min()[axis]) / (bounds.max()[axis] - bounds.min()[axis])
    }

    #[test]
    fn the_shell_has_no_roof() {
        let size = [6.0, 4.0, 10.0];
        let params = Params {
            kind: Kind::RuinShell,
            style: None,
            features: Vec::new(),
            front: None,
        };
        let site = site(size);
        let mesh = exact_mesh(&params, &site);
        let bounds = Box3::from_size(size).expect("a valid box");
        for &(corners, _) in &mesh.triangles {
            let normal = crate::solid::facet(corners);
            let length = dot3(normal, normal).sqrt();
            if length <= 0.0 || (normal[1] / length).abs() <= 0.9 {
                continue;
            }
            let covered = corners.iter().all(|&p| {
                let [fx, fy, fz] = [0, 1, 2].map(|axis| fraction(p, bounds, axis));
                (0.25 - 1e-4..=0.75 + 1e-4).contains(&fx)
                    && (0.2 - 1e-4..=0.8 + 1e-4).contains(&fz)
                    && fy > 0.1
            });
            assert!(!covered, "roof triangle {corners:?}");
        }
    }

    fn dot3(a: [f32; 3], b: [f32; 3]) -> f32 {
        a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
    }

    fn sub3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
        [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
    }

    fn cross3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    }

    fn ray_triangle(origin: [f32; 3], dir: [f32; 3], triangle: [[f32; 3]; 3]) -> Option<f32> {
        let [a, b, c] = triangle;
        let e1 = sub3(b, a);
        let e2 = sub3(c, a);
        let p = cross3(dir, e2);
        let det = dot3(e1, p);
        if det.abs() <= 1e-7 {
            return None;
        }
        let inv = 1.0 / det;
        let tvec = sub3(origin, a);
        let u = dot3(tvec, p) * inv;
        if !(0.0..=1.0).contains(&u) {
            return None;
        }
        let q = cross3(tvec, e1);
        let v = dot3(dir, q) * inv;
        if v < 0.0 || u + v > 1.0 {
            return None;
        }
        let t = dot3(e2, q) * inv;
        (t > 1e-6).then_some(t)
    }

    #[test]
    fn the_arch_doorway_is_open() {
        let size = [4.0, 6.0, 10.0];
        let params = Params {
            kind: Kind::RuinArch,
            style: None,
            features: Vec::new(),
            front: None,
        };
        let site = site(size);
        let mesh = exact_mesh(&params, &site);
        let bounds = Box3::from_size(size).expect("a valid box");
        let origin = [
            bounds.min()[0] - 1.0,
            bounds.min()[1] + 0.3 * size[1],
            bounds.min()[2] + 0.5 * size[2],
        ];
        for &(corners, _) in &mesh.triangles {
            assert!(
                ray_triangle(origin, [1.0, 0.0, 0.0], corners).is_none(),
                "triangle {corners:?} blocks the arch doorway"
            );
        }
    }

    #[test]
    fn the_shell_is_open_at_its_windows_and_doors() {
        // Z-long and x-long (turned) boxes, with and without a lawn (the lawn shell's openings
        // are checked on the z-long box, the shape of both its rows); no beams, which may cross
        // a ray.
        for size in [[6.0, 4.0, 10.0], [10.0, 4.0, 6.0]] {
            let z_long = size[2] > size[0];
            for features in [Vec::new(), vec![Feature::Lawn]] {
                let mesh = ruin(Kind::RuinShell, features.clone(), size);
                let bounds = Box3::from_size(size).expect("a valid box");
                let hits = |origin: [f32; 3], dir: [f32; 3]| {
                    mesh.triangles
                        .iter()
                        .any(|(t, _)| ray_triangle(origin, dir, *t).is_some())
                };
                let centre = bounds.point_at([0.5, 1.0 / 3.0, 0.5]);
                if features.contains(&Feature::Lawn) {
                    if z_long {
                        assert!(
                            !hits(centre, [1.0, 0.0, 0.0]),
                            "{size:?}: +x collapsed side is open"
                        );
                        assert!(
                            !hits(bounds.point_at([0.5, 1.0 / 3.0, 0.34]), [-1.0, 0.0, 0.0]),
                            "{size:?}: first slot window"
                        );
                        assert!(
                            !hits(bounds.point_at([0.5, 1.0 / 3.0, 0.62]), [-1.0, 0.0, 0.0]),
                            "{size:?}: second slot window"
                        );
                        assert!(
                            !hits(bounds.point_at([0.35, 1.0 / 3.0, 0.5]), [0.0, 0.0, 1.0]),
                            "{size:?}: off-centre front door"
                        );
                        assert!(
                            !hits(bounds.point_at([0.52, 1.0 / 3.0, 0.5]), [0.0, 0.0, -1.0]),
                            "{size:?}: back breach"
                        );
                        assert!(
                            hits(bounds.point_at([0.5, 1.0 / 3.0, 0.48]), [-1.0, 0.0, 0.0]),
                            "{size:?}: pier between slots"
                        );
                    }
                    continue;
                }
                for dir in [
                    [1.0, 0.0, 0.0],
                    [-1.0, 0.0, 0.0],
                    [0.0, 0.0, 1.0],
                    [0.0, 0.0, -1.0],
                ] {
                    assert!(
                        !hits(centre, dir),
                        "{size:?} {features:?}: ray {dir:?} from {centre:?} hits the shell"
                    );
                }
                // A quarter along the long side a pier still stands, so an empty mesh fails.
                let (pier, dir) = if z_long {
                    (bounds.point_at([0.5, 1.0 / 3.0, 0.25]), [1.0, 0.0, 0.0])
                } else {
                    (bounds.point_at([0.25, 1.0 / 3.0, 0.5]), [0.0, 0.0, 1.0])
                };
                assert!(
                    hits(pier, dir),
                    "{size:?} {features:?}: ray {dir:?} from {pier:?} misses the pier"
                );
            }
        }
    }

    /// At all three rows' budgets the portal house's mouth is at least half the box deep and
    /// ends in black, its lining darkens inward, and a shoulder slopes down on each side of it.
    #[test]
    fn the_portal_mouth_is_deep_and_closed() {
        let size = [16.0f32, 32.5, 16.0];
        let bounds = Box3::from_size(size).expect("a valid box");
        let params: Params = toml_row(r#"{ kind = "portal_house" }"#)
            .try_into()
            .expect("params");
        let luma = |c: [u8; 3]| c.iter().map(|&v| u32::from(v)).sum::<u32>();
        for budget in [650, 320, 200] {
            let mesh = mesh(
                &params,
                &Site {
                    size,
                    seed: 0,
                    budget,
                },
            );
            // Every budget, the coarsest far row's included, buys the pitched cap.
            assert!(
                mesh.triangles
                    .iter()
                    .zip(&mesh.corner_colours)
                    .filter(|(_, c)| c.contains(&PORTAL_CAP.0))
                    .any(|((t, _), _)| t.iter().any(|p| (p[1] - size[1]).abs() < 1e-3)),
                "budget {budget}: no pitched cap at the top"
            );
            // The nearest triangle along `dir`: its distance, colour and facet.
            let hit = |origin: [f32; 3], dir: [f32; 3]| {
                mesh.triangles
                    .iter()
                    .zip(&mesh.corner_colours)
                    .filter_map(|((t, _), c)| ray_triangle(origin, dir, *t).map(|d| (d, c[0], *t)))
                    .min_by(|a, b| a.0.total_cmp(&b.0))
                    .unwrap_or_else(|| panic!("budget {budget}: nothing at {origin:?}"))
            };
            let front = colour_z(&mesh, PORTAL_TRIM)
                .into_iter()
                .map(|z| z_fraction(z, size[2]))
                .filter(|z| *z < 0.7)
                .fold(0.0, f32::max);
            // The last two stand just inside an opening half the box wide.
            for f in [[0.5, 0.55], [0.5, 0.8], [0.26, 0.55], [0.74, 0.55]] {
                let mut origin = bounds.point_at([f[0], f[1], 1.0]);
                origin[2] += 1.0;
                let (distance, colour, t) = hit(origin, [0.0, 0.0, -1.0]);
                let back = z_fraction(origin[2] - distance, size[2]);
                assert_eq!(colour, MOUTH_BACK.0, "budget {budget}: {f:?} ends in black");
                assert!(crate::solid::facet(t)[2] > 0.0, "it faces the mouth");
                assert!(
                    back > 0.0 && front - back >= 0.5,
                    "{budget}: {front}..{back}"
                );
            }
            let floor = [0.48, 0.32, 0.16].map(|z| {
                let (_, colour, t) = hit(bounds.point_at([0.5, 0.6, z]), [0.0, -1.0, 0.0]);
                assert!(crate::solid::facet(t)[1] > 0.0, "the floor faces up");
                luma(colour)
            });
            assert!(floor[0] > floor[1] && floor[1] > floor[2], "{floor:?}");
            assert!(floor[2] > luma(MOUTH_BACK.0));
            for x in [0.15, 0.85] {
                let height = |z: f32| {
                    let from = bounds.point_at([x, 1.1, z]);
                    (from[1] - hit(from, [0.0, -1.0, 0.0]).0 - bounds.min()[1]) / size[1]
                };
                let tops = [0.67, 0.75, 0.85].map(height);
                assert!(tops[0] > tops[1] && tops[1] > tops[2], "{budget}: {tops:?}");
                assert!(tops[0] > 0.6 && tops[2] < 0.65, "{budget}: {tops:?}");
            }
        }
    }

    /// The unstretched mesh of a `kind` ruin with no style or features, in a box `size`.
    fn ruin(kind: Kind, features: Vec<Feature>, size: [f32; 3]) -> OpenModelMesh {
        let params = Params {
            kind,
            style: None,
            features,
            front: None,
        };
        exact_mesh(&params, &site(size))
    }

    #[test]
    fn the_chimney_is_the_tallest_part() {
        let size = [10.0, 6.0, 4.0];
        let mesh = ruin(Kind::RuinChimney, Vec::new(), size);
        let bounds = Box3::from_size(size).expect("a valid box");
        let mut tall = 0;
        for &(corners, _) in &mesh.triangles {
            for p in corners {
                if p[1] > 0.5 * size[1] {
                    tall += 1;
                    let fx = fraction(p, bounds, 0);
                    assert!(
                        (0.30..=0.50).contains(&fx),
                        "tall vertex {p:?} at x fraction {fx}"
                    );
                }
            }
        }
        assert!(tall > 0, "the chimney rises above half the box height");
    }

    #[test]
    fn the_chimney_shoulders_are_wider_than_its_stack() {
        let size = [10.0, 6.0, 4.0];
        let mesh = ruin(Kind::RuinChimney, Vec::new(), size);
        let brick = corners_in(&mesh, RUIN_BRICK);
        let span = |y: f32| {
            let xs = brick
                .iter()
                .filter(|p| (p[1] - y * size[1]).abs() < 1e-3)
                .map(|p| p[0]);
            xs.clone().fold(f32::MIN, f32::max) - xs.fold(f32::MAX, f32::min)
        };
        // The breast's top (0.27) against the stack's foot (0.38).
        assert!(
            span(0.27) > 2.0 * span(0.38),
            "{} {}",
            span(0.27),
            span(0.38)
        );
    }

    #[test]
    fn the_fireplace_opens_on_plus_z() {
        let size = [10.0, 6.0, 4.0];
        let mesh = ruin(Kind::RuinChimney, Vec::new(), size);
        let mouth = corners_in(&mesh, FIREPLACE);
        assert!(!mouth.is_empty());
        // The flue on top is the only other fireplace face.
        assert!(
            mouth
                .iter()
                .filter(|p| p[1] < 0.5 * size[1])
                .all(|p| p[2] > 0.0),
            "{mouth:?}"
        );
    }

    #[test]
    fn beams_only_where_asked_and_inside_the_shell() {
        let size = [6.0, 4.0, 10.0];
        let with = ruin(Kind::RuinShell, vec![Feature::Beams], size);
        let without = ruin(Kind::RuinShell, Vec::new(), size);
        assert!(!corners_in(&with, CHARRED).is_empty());
        assert!(corners_in(&without, CHARRED).is_empty());
        let bounds = |mesh: &OpenModelMesh| {
            crate::solid::bounds(mesh.triangles.iter().flat_map(|(c, _)| c.iter().copied()))
        };
        assert_eq!(bounds(&with), bounds(&without));
    }

    #[test]
    fn castle_ring_fills_its_boxes_within_budget() {
        check_rows::<Wall>(
            &[(
                recipe_case("castle-ring", r#"{ kind = "castle_ring" }"#),
                &[
                    ([112.0, 18.0, 115.5], (36, 0)),
                    ([128.0, 18.0, 132.0], (36, 0)),
                ],
            )],
            CheckOpts {
                fit: Wall::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn the_castle_ring_at_360_draws_all_its_triangles() {
        let params: Params = toml_row(r#"{ kind = "castle_ring" }"#)
            .try_into()
            .expect("params");
        for size in [[112.0, 18.0, 115.5], [128.0, 18.0, 132.0]] {
            let at = |budget| {
                mesh(
                    &params,
                    &Site {
                        size,
                        seed: 0,
                        budget,
                    },
                )
            };
            let row = at(360);
            let huge = at(100_000);
            assert_eq!(
                row.triangles.len(),
                huge.triangles.len(),
                "{size:?}: 360 triangles draws {} of {} triangles",
                row.triangles.len(),
                huge.triangles.len()
            );
            assert!(
                row.triangles.len() <= 360,
                "{size:?} over the 360-triangle budget: {}",
                row.triangles.len()
            );
        }
    }

    #[test]
    fn the_castle_ring_courtyard_centre_is_empty() {
        let params: Params = toml_row(r#"{ kind = "castle_ring" }"#)
            .try_into()
            .expect("params");
        for size in [[112.0, 18.0, 115.5], [128.0, 18.0, 132.0]] {
            let m = mesh(
                &params,
                &Site {
                    size,
                    seed: 0,
                    budget: 360,
                },
            );
            for (corners, _) in &m.triangles {
                for p in corners {
                    let central = p[0].abs() < 0.20 * size[0] && p[2].abs() < 0.20 * size[2];
                    assert!(
                        !(central && p[1] > 0.2),
                        "{size:?}: geometry at {p:?} rises over the courtyard centre"
                    );
                }
            }
            let origin = [0.0, size[1] + 1.0, 0.0];
            assert!(
                m.triangles
                    .iter()
                    .all(|(t, _)| ray_triangle(origin, [0.0, -1.0, 0.0], *t).is_none()),
                "{size:?}: a surface covers the courtyard centre"
            );
        }
    }
}
