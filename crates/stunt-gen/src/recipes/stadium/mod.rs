//! The stadium recipe (#2346).
//!
//! The kinds are a bowl, a ballfield, a stand, a flat footprint, a floodlight tower (#2948),
//! the football stadium's side and end stands (#2689), a domed round hall (#2949) and a
//! free-standing seat block (#3462).
//!
//! Each kind builds at yaw 0 in the box as given; `front` turns the kind's own plan
//! (`n` is `+z`, `s` `-z`, `e` `+x`, `w` `-x`), a seat block fronting north when no side is
//! named. Shares are of the box: `x` across,
//! `z` along, `y` up. Paint is a decal on the face under it; the footprint is a flat
//! [`Canvas`].

use core::f32::consts::{FRAC_1_SQRT_2, PI, TAU};

use serde::Deserialize;
use stunt_core::contracts::EmissiveMaterial;

use crate::parts::cable::strut;
use crate::parts::mark::{self, UP};
use crate::parts::post::{post, post_row};
use crate::parts::tiers::tiers;
use crate::prelude::*;
use crate::solid::{BottomCap, Caps, Face, PrismSpec, Round, SideShading, dot, facet, prism};

mod racetrack;

/// The stadium recipe.
#[derive(Clone, Copy, Debug)]
pub struct Stadium;

/// Which stadium structure a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A ring bowl of seats round a field.
    Bowl,
    /// A flat ballfield with corner seats.
    Ballfield,
    /// A single straight stand facing its field.
    Stand,
    /// A flat plan of the bowl's rings, floor and pitch.
    Footprint,
    /// A floodlight tower on a tapered pole, its lamps facing `front`.
    LightTower,
    /// Tiered seats rising from the `front` side to a back wall, rectangular in plan.
    SideStand,
    /// Tiered seats in three banks, widest on the `front` side, inside a pale wall.
    EndStand,
    /// A round hall under a low ribbed dome, with a glazed band and a canopy over each of four
    /// doors.
    Arena,
    /// A small free-standing block of stepped seating, low at `front` and tall at its back.
    SeatBlock,
    /// An oval dirt track round an infield, a roofed grandstand and small buildings.
    Racetrack,
}

/// A stadium row's paint style.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Style {
    /// Blue seats and pale walls.
    #[default]
    Blue,
    /// Rust-brown seats (`swatch::DARK_WOOD`, which the island recolour keeps brown, where blue takes
    /// the seat colour; `swatch::BRICK` draws bright red there).
    Rust,
}

/// An extra a stadium row may ask for.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Feature {
    /// A gate block on the bowl's `front` side.
    Gate,
    /// Goalposts at each end of the bowl's field.
    Goalposts,
    /// A baseball diamond painted on the field.
    Diamond,
    /// Floodlight masts and lamps.
    Floodlights,
    /// A low rim wall replacing the bowl's outer wall.
    Rim,
    /// A rectangular pitch painted on the field.
    Pitch,
    /// A footprint floor in dirt instead of field green.
    Bare,
    /// Two struts bracing a light tower's pole.
    Supports,
    /// A side stand's glazed press gallery, or an end stand's press box.
    PressBox,
    /// Two masts on an end stand's press box, to the top of the box, its wings stopping below
    /// them.
    Masts,
    /// Dark openings: a door in a side stand's outer back wall; gates in an end stand's, or,
    /// where its back is low, a player tunnel in a pale wall facing the field.
    Doorway,
    /// An end stand's back bank at half the wings' height, round a strip of field.
    LowBack,
}

/// What a stadium row says.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which stadium structure it is.
    pub kind: Kind,
    /// The paint style; blue when absent.
    #[serde(default)]
    pub style: Style,
    /// The side the kind's plan fronts; south when absent.
    #[serde(default)]
    pub front: Option<Side>,
    /// Extra dressing; empty when absent.
    #[serde(default)]
    pub features: Vec<Feature>,
}

/// The seat colour: a mauve-blue likeness colour, chosen so it snaps outside the
/// water ramp (palette 136-143), into which `swatch::DARK_BLUE` and the deeper
/// mauve-blue `0x6c70a8` both fall (entries 141 and 142); every closed seat solid
/// has a level underside, so an unmarked water-ramp seat would fail the level gate. This
/// greyer mauve-blue snaps to entry 155.
const SEAT_BLUE: Colour = Colour::hex(0x78_7d_a0);

/// Walls: a pale warm stone, which snaps to entry 151.
const WALL_STONE: Colour = Colour::hex(0xd0_c0_b0);

/// Aisles, canopies, posts and masts: a blue-grey that snaps to entry 158; the island recolour
/// keeps it a cool grey beside the stone walls.
const CONCRETE_COOL: Colour = Colour::hex(0xa8_ac_c0);

/// The night glow of a floodlight tower's lamp heads.
const HEAD_GLOW: [u8; 3] = [235, 210, 145];
/// The night glow of the head on a bowl's or ballfield's corner mast.
const CORNER_GLOW: [u8; 3] = [165, 145, 92];
/// The night glow of a lamp rack's back plate, the side of it away from the lamps.
const PLATE_GLOW: [u8; 3] = [124, 106, 62];
/// The night glow of a floodlight tower's pole.
const POLE_GLOW: [u8; 3] = [112, 98, 64];

/// The palette index a floodlight lamp glows in.
const LAMP_INDEX: u8 = 218;

/// The paint roles one style gives a kind, taken from [`swatch`] plus the local [`SEAT_BLUE`], [`WALL_STONE`] and [`CONCRETE_COOL`].
#[derive(Clone, Copy, Debug)]
struct Roles {
    /// Seat banks, stand decks and corner seats.
    seat: Colour,
    /// The other shade where a stand's tiers alternate.
    seat_alt: Colour,
    /// Outer walls, stand back and end walls.
    wall: Colour,
    /// Aisles, canopy and posts, gate blocks and dugouts.
    concrete: Colour,
    /// The field and pitch grass.
    field: Colour,
    /// A rust pitch's track and the ballfield's dirt work.
    dirt: Colour,
    /// Field lines.
    line: Colour,
    /// Goalposts: a dark red that rises above the wall.
    goal: Colour,
    /// The bowl rim's colour.
    rim: Colour,
}

/// The roles `style` gives.
fn roles(style: Style) -> Roles {
    match style {
        Style::Blue => Roles {
            seat: SEAT_BLUE,
            seat_alt: SEAT_BLUE.lighter(0.15),
            wall: WALL_STONE,
            concrete: CONCRETE_COOL,
            field: swatch::GRASS,
            dirt: swatch::DIRT,
            line: swatch::WHITE,
            goal: swatch::DARK_RED,
            rim: WALL_STONE,
        },
        Style::Rust => Roles {
            seat: swatch::DARK_WOOD,
            seat_alt: swatch::DARK_WOOD.darker(0.18),
            wall: WALL_STONE,
            concrete: CONCRETE_COOL,
            field: swatch::GRASS,
            dirt: swatch::DIRT,
            line: swatch::WHITE,
            goal: swatch::DARK_RED,
            rim: WALL_STONE,
        },
    }
}

impl Recipe for Stadium {
    const NAME: &'static str = "stadium";
    const FLOOR: u32 = 200;
    const FIT: FitMode = FitMode::Exact;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let Ok(bounds) = site.box3() else {
            return;
        };
        let mut budget = site.budget();
        // A seat block fronts north (+z) when its row names no side; other kinds front south.
        let front = if p.kind == Kind::SeatBlock {
            p.front.unwrap_or(Side::N)
        } else {
            p.front.unwrap_or_default()
        };
        let painted = roles(p.style);
        match p.kind {
            Kind::Bowl => bowl(p, bounds, front, painted, &mut budget, m),
            Kind::Ballfield => ballfield(p, bounds, front, painted, &mut budget, m),
            Kind::Stand => stand(bounds, front, painted, &mut budget, m),
            Kind::Footprint => footprint(p, bounds, painted, &mut budget, m),
            Kind::LightTower => light_tower(p, bounds, front, &mut budget, m),
            Kind::SideStand => side_stand(p, bounds, front, painted, &mut budget, m),
            Kind::EndStand => end_stand(p, bounds, front, painted, &mut budget, m),
            Kind::Arena => arena(bounds, &mut budget, m),
            Kind::SeatBlock => seat_block(bounds, front, painted, &mut budget, m),
            Kind::Racetrack => racetrack::build(bounds, &mut budget, m),
        }
        m.ground_swatches();
    }

    fn check(p: &Params) -> Result<(), RecipeError> {
        let allowed: &[Feature] = match p.kind {
            Kind::Bowl => &[
                Feature::Gate,
                Feature::Goalposts,
                Feature::Diamond,
                Feature::Floodlights,
                Feature::Rim,
                Feature::Pitch,
            ],
            Kind::Ballfield => &[Feature::Floodlights],
            Kind::Footprint => &[Feature::Bare, Feature::Rim, Feature::Pitch],
            Kind::Stand | Kind::Arena | Kind::SeatBlock | Kind::Racetrack => &[],
            Kind::LightTower => &[Feature::Supports],
            Kind::SideStand => &[Feature::PressBox, Feature::Doorway],
            Kind::EndStand => &[
                Feature::PressBox,
                Feature::Masts,
                Feature::LowBack,
                Feature::Doorway,
            ],
        };
        for feature in &p.features {
            if !allowed.contains(feature) {
                return Err(RecipeError::invalid(format!(
                    "{:?} does not draw {:?}",
                    p.kind, feature
                )));
            }
        }
        if p.kind == Kind::Bowl
            && has(&p.features, Feature::Pitch)
            && has(&p.features, Feature::Diamond)
        {
            return Err(RecipeError::invalid(
                "a bowl paints a pitch or a diamond, not both",
            ));
        }
        if has(&p.features, Feature::Masts) && !has(&p.features, Feature::PressBox) {
            return Err(RecipeError::invalid("masts stand on a press box"));
        }
        Ok(())
    }
}

/// Whether `features` asks for `feature`.
fn has(features: &[Feature], feature: Feature) -> bool {
    features.contains(&feature)
}

/// The ring facet count for a budget with `left` triangles unspent: 16 at 600 or
/// more, 12 at 300 or more, else 10, so no bowl is an octagon.
fn facets_for(left: u32) -> usize {
    if left >= 600 {
        16
    } else if left >= 300 {
        12
    } else {
        10
    }
}

/// The look of a flat face that also glows `glow` at night.
fn glowing(glow: [u8; 3]) -> Look {
    Look::Emissive(EmissiveMaterial::night(glow))
}

/// One closed flat-shaded solid model of `solid` in `colour`.
fn solid_model(solid: Solid, colour: Colour) -> Model {
    solid_model_as(solid, colour, Look::Flat)
}

/// [`solid_model`] drawn with `look`.
fn solid_model_as(solid: Solid, colour: Colour, look: Look) -> Model {
    let mut model = Model::new();
    model.add(solid, colour, look);
    model
}

/// A closed flat-shaded box from metre corners `lo` to `hi`, or empty when invalid.
fn box_model(lo: [f32; 3], hi: [f32; 3], colour: Colour) -> Model {
    box_model_as(lo, hi, colour, Look::Flat)
}

/// [`box_model`] drawn with `look`.
fn box_model_as(lo: [f32; 3], hi: [f32; 3], colour: Colour, look: Look) -> Model {
    match Box3::try_new(lo, hi) {
        Ok(region) => solid_model_as(Solid::box_(region), colour, look),
        Err(_) => Model::new(),
    }
}

/// Turns each face of a convex `solid` to face away from its vertices' middle.
fn outward(mut solid: Solid) -> Solid {
    let n = solid.verts.len().max(1) as f32;
    let mut mid = [0.0; 3];
    for v in &solid.verts {
        mid = [mid[0] + v[0] / n, mid[1] + v[1] / n, mid[2] + v[2] / n];
    }
    for i in 0..solid.faces.len() {
        let Some(&face) = solid.faces.get(i) else {
            continue;
        };
        let corners = solid.corners(face);
        let centre = [
            (corners[0][0] + corners[1][0] + corners[2][0]) / 3.0,
            (corners[0][1] + corners[1][1] + corners[2][1]) / 3.0,
            (corners[0][2] + corners[1][2] + corners[2][2]) / 3.0,
        ];
        let away = [centre[0] - mid[0], centre[1] - mid[1], centre[2] - mid[2]];
        if dot(facet(corners), away) < 0.0
            && let Some(f) = solid.faces.get_mut(i)
        {
            f.v.swap(1, 2);
        }
    }
    solid
}

/// A closed hexahedron from cyclic `top` corners and their `bottom` counterparts
/// (same `x`, `z` order), wound outward.
fn hexa(top: [[f32; 3]; 4], bottom: [[f32; 3]; 4]) -> Solid {
    let mut verts = Vec::with_capacity(8);
    verts.extend(top);
    verts.extend(bottom);
    // Top, bottom reversed so it faces down, then the sides.
    let mut faces = vec![
        Face {
            v: [0, 1, 2],
            smooth: false,
        },
        Face {
            v: [0, 2, 3],
            smooth: false,
        },
        Face {
            v: [4, 6, 5],
            smooth: false,
        },
        Face {
            v: [4, 7, 6],
            smooth: false,
        },
    ];
    for k in 0..4u32 {
        let next = (k + 1) % 4;
        faces.push(Face {
            v: [k, next, 4 + next],
            smooth: false,
        });
        faces.push(Face {
            v: [k, 4 + next, 4 + k],
            smooth: false,
        });
    }
    outward(Solid { verts, faces })
}

/// A closed triangular prism from `bottom` corners and their `top` counterparts,
/// wound outward.
fn wedge(bottom: [[f32; 3]; 3], top: [[f32; 3]; 3]) -> Solid {
    let mut verts = Vec::with_capacity(6);
    verts.extend(bottom);
    verts.extend(top);
    let mut faces = vec![
        Face {
            v: [3, 4, 5],
            smooth: false,
        },
        Face {
            v: [0, 2, 1],
            smooth: false,
        },
    ];
    for k in 0..3u32 {
        let next = (k + 1) % 3;
        faces.push(Face {
            v: [k, next, 3 + next],
            smooth: false,
        });
        faces.push(Face {
            v: [k, 3 + next, 3 + k],
            smooth: false,
        });
    }
    outward(Solid { verts, faces })
}

/// An ellipse in the `x`/`z` plane: a centre and a radius along each axis, in metres.
#[derive(Clone, Copy, Debug)]
struct Ellipse {
    /// The centre's `(x, z)`.
    centre: [f32; 2],
    /// The radii along `x` and `z`.
    radii: [f32; 2],
}

/// `ring(section, n)`: a closed solid made by turning the closed `(r, h)` section
/// polygon about the ellipse's vertical axis in `n` facets; `r` is a share of the
/// half-extent and `h` a share of `height`.
fn ring(ellipse: Ellipse, height: f32, section: &[(f32, f32)], n: usize) -> Solid {
    let facets = n.max(3);
    let ring_count = section.len();
    let mut verts = Vec::with_capacity(facets * ring_count);
    for &(r, h) in section {
        for k in 0..facets {
            let angle = TAU * k as f32 / facets as f32;
            let (sin, cos) = angle.sin_cos();
            verts.push([
                ellipse.centre[0] + r * ellipse.radii[0] * cos,
                h * height,
                ellipse.centre[1] + r * ellipse.radii[1] * sin,
            ]);
        }
    }
    let ix = |i: usize, k: usize| -> u32 { u32::try_from(i * facets + k).unwrap_or(u32::MAX) };
    let mut faces = Vec::new();
    for i in 0..ring_count {
        let next_i = (i + 1) % ring_count;
        if next_i == i {
            continue;
        }
        for k in 0..facets {
            let next_k = (k + 1) % facets;
            faces.push(Face {
                v: [ix(i, k), ix(next_i, k), ix(next_i, next_k)],
                smooth: false,
            });
            faces.push(Face {
                v: [ix(i, k), ix(next_i, next_k), ix(i, next_k)],
                smooth: false,
            });
        }
    }
    Solid { verts, faces }
}

/// A ground plan: box shares `(across, along-front)` mapped to metres about a centre.
/// `along` runs from the edge opposite `front` (0) to the `front` edge (1).
#[derive(Clone, Copy, Debug)]
struct Plan {
    /// The centre's `(x, z)`.
    centre: [f32; 2],
    /// The unit `front` direction in `(x, z)`.
    along_dir: [f32; 2],
    /// The unit across direction in `(x, z)`.
    across_dir: [f32; 2],
    /// The metres spanned along `front`.
    along_span: f32,
    /// The metres spanned across.
    across_span: f32,
}

impl Plan {
    /// The plan of the whole `bounds` box fronting `front`.
    fn of_box(bounds: Box3, front: Side) -> Self {
        let [w, _h, l] = bounds.size();
        let [cx, _y, cz] = bounds.center();
        let (along_dir, along_span, across_span) = match front {
            Side::N => ([0.0, 1.0], l, w),
            Side::S => ([0.0, -1.0], l, w),
            Side::E => ([1.0, 0.0], w, l),
            Side::W => ([-1.0, 0.0], w, l),
        };
        let across_dir = [along_dir[1], -along_dir[0]];
        Self {
            centre: [cx, cz],
            along_dir,
            across_dir,
            along_span,
            across_span,
        }
    }

    /// The plan of an ellipse sub-box: `centre` and radii along `x` and `z`.
    fn of_ellipse(ellipse: Ellipse, front: Side) -> Self {
        let box_centre = [ellipse.centre[0], 0.0, ellipse.centre[1]];
        let bounds = Box3::try_new(
            [
                box_centre[0] - ellipse.radii[0],
                0.0,
                box_centre[2] - ellipse.radii[1],
            ],
            [
                box_centre[0] + ellipse.radii[0],
                1.0,
                box_centre[2] + ellipse.radii[1],
            ],
        )
        .unwrap_or_else(|_| Box3::unit());
        Self::of_box(bounds, front)
    }

    /// The `(x, z)` of shares `(across, along)`.
    fn xz(&self, across: f32, along: f32) -> [f32; 2] {
        let a = (along - 0.5) * self.along_span;
        let b = (across - 0.5) * self.across_span;
        [
            self.centre[0] + self.along_dir[0] * a + self.across_dir[0] * b,
            self.centre[1] + self.along_dir[1] * a + self.across_dir[1] * b,
        ]
    }

    /// The point at shares `(across, along, h)` with `h` a share of the box height.
    fn point(&self, across: f32, along: f32, h: f32, height: f32) -> [f32; 3] {
        let [x, z] = self.xz(across, along);
        [x, h * height, z]
    }

    /// The radius along `front`, in metres.
    fn along_radius(&self) -> f32 {
        self.along_span / 2.0
    }

    /// The radius across, in metres.
    fn across_radius(&self) -> f32 {
        self.across_span / 2.0
    }
}

/// A closed paint slab: the share-space polygon `points` `(across, along)` extruded
/// as a thin closed solid from height share `h0` to `h1`, or empty when degenerate.
fn paint_slab(
    plan: Plan,
    points: &[[f32; 2]],
    h0: f32,
    h1: f32,
    height: f32,
    colour: Colour,
) -> Model {
    let outline: Vec<[f32; 2]> = points.iter().map(|&[ac, af]| plan.xz(ac, af)).collect();
    let Ok(profile) = Profile::poly(&outline) else {
        return Model::new();
    };
    match Solid::extrude(&profile, Axis::Y, h0 * height..h1 * height, Caps::Both) {
        Ok(solid) => solid_model(solid, colour),
        Err(_) => Model::new(),
    }
}

/// The corners of the strip of share `width` along `a` to `b`; `None` when they are one point.
fn strip_corners(a: [f32; 2], b: [f32; 2], width: f32) -> Option<[[f32; 2]; 4]> {
    let d = [b[0] - a[0], b[1] - a[1]];
    let len = (d[0] * d[0] + d[1] * d[1]).sqrt();
    if len.partial_cmp(&0.0) != Some(core::cmp::Ordering::Greater) {
        return None;
    }
    let perp = [-d[1] / len * width / 2.0, d[0] / len * width / 2.0];
    Some([
        [a[0] - perp[0], a[1] - perp[1]],
        [a[0] + perp[0], a[1] + perp[1]],
        [b[0] + perp[0], b[1] + perp[1]],
        [b[0] - perp[0], b[1] - perp[1]],
    ])
}

/// The four corners of the diamond with home corner at `home` (share space), centre
/// `centre` and half-diagonal `half`: home, across+, far, across-. The far corner is
/// home mirrored through the centre, so home may lie on either side of it.
fn diamond_corners(home: [f32; 2], centre: [f32; 2], half: f32) -> [[f32; 2]; 4] {
    [
        home,
        [centre[0] + half, centre[1]],
        [2.0 * centre[0] - home[0], 2.0 * centre[1] - home[1]],
        [centre[0] - half, centre[1]],
    ]
}

/// A closed box in plan shares `(across, along, h)` ranges, in `colour`.
fn plan_box(
    plan: Plan,
    across: (f32, f32),
    along: (f32, f32),
    h: (f32, f32),
    height: f32,
    colour: Colour,
) -> Model {
    plan_box_as(plan, across, along, h, height, colour, Look::Flat)
}

/// [`plan_box`] drawn with `look`.
fn plan_box_as(
    plan: Plan,
    across: (f32, f32),
    along: (f32, f32),
    h: (f32, f32),
    height: f32,
    colour: Colour,
    look: Look,
) -> Model {
    let a = plan.point(across.0, along.0, h.0, height);
    let b = plan.point(across.1, along.1, h.1, height);
    let lo = [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])];
    let hi = [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])];
    box_model_as(lo, hi, colour, look)
}

/// Builds the bowl into `m`, spending from `budget` in piece order.
fn bowl(p: &Params, bounds: Box3, front: Side, painted: Roles, budget: &mut Budget, m: &mut Model) {
    let [w, height, l] = bounds.size();
    let [cx, _y, cz] = bounds.center();
    let gate = has(&p.features, Feature::Gate);
    let rim = has(&p.features, Feature::Rim);
    // Goalposts stand above the wall, so with them the seats and wall stop at 0.7 of the box.
    let hs = if has(&p.features, Feature::Goalposts) {
        0.7
    } else {
        1.0
    };
    // With a gate, pieces 1-4 sit in the box less a 0.06 strip on the front side.
    let mut radii = [w / 2.0, l / 2.0];
    let mut centre = [cx, cz];
    if gate {
        match front {
            Side::N => {
                radii[1] *= 0.94;
                centre[1] -= 0.03 * l;
            }
            Side::S => {
                radii[1] *= 0.94;
                centre[1] += 0.03 * l;
            }
            Side::E => {
                radii[0] *= 0.94;
                centre[0] -= 0.03 * w;
            }
            Side::W => {
                radii[0] *= 0.94;
                centre[0] += 0.03 * w;
            }
        }
    }
    let n = facets_for(budget.left());
    // A ring whose corners miss the `z` ends (ten sides) is widened until they reach them.
    let reach = (0..n)
        .map(|k| (TAU * k as f32 / n as f32).sin().abs())
        .fold(0.0, f32::max);
    radii[1] /= reach;
    let ellipse = Ellipse { centre, radii };
    let plan = Plan::of_ellipse(ellipse, front);

    // 1. Seat bank; 2. outer wall or rim, the piece reaching h 1.0.
    let seat_section = if rim {
        [(0.4928, 0.0), (0.792, 0.0), (0.792, 0.315), (0.4928, 0.021)]
    } else {
        [
            (0.56, 0.0),
            (0.899, 0.0),
            (0.899, 0.90 * hs),
            (0.56, 0.06 * hs),
        ]
    };
    let slope = if rim {
        ((0.4928, 0.021), (0.792, 0.315))
    } else {
        ((0.56, 0.06 * hs), (0.899, 0.90 * hs))
    };
    let seats = m.try_add(
        budget,
        solid_model(ring(ellipse, height, &seat_section, n), painted.seat),
    );
    if rim {
        let section = [(0.88, 0.0), (1.0, 0.0), (1.0, 1.0), (0.88, 1.0)];
        m.try_add(
            budget,
            solid_model(ring(ellipse, height, &section, n), painted.rim),
        );
    } else {
        let section = [(0.90, 0.0), (1.0, 0.0), (1.0, hs), (0.90, hs)];
        m.try_add(
            budget,
            solid_model(ring(ellipse, height, &section, n), painted.wall),
        );
    }

    // 3. The field prism.
    let field = prism(PrismSpec {
        sides: n,
        top_radius: 1.0,
        phase_radians: 0.0,
        side_shading: SideShading::Faceted,
        bottom_cap: BottomCap::Capped,
    })
    .fit(
        [
            centre[0] - 0.558 * radii[0],
            0.0,
            centre[1] - 0.558 * radii[1],
        ],
        [
            centre[0] + 0.558 * radii[0],
            0.02 * height,
            centre[1] + 0.558 * radii[1],
        ],
    );
    // 4. The field paint: a pitch or a diamond, as decals on the field.
    if m.try_add(budget, solid_model(field, painted.field)) {
        bowl_paint(p, plan, painted, height, budget, m);
    }

    // 5. The gate block on the front side, in the full box.
    if gate {
        let full = Plan::of_box(bounds, front);
        m.try_add(
            budget,
            plan_box(
                full,
                (0.40, 0.60),
                (0.94, 1.0),
                (0.0, 0.55),
                height,
                painted.concrete,
            ),
        );
    }

    // 7. Goalposts at each field end.
    if has(&p.features, Feature::Goalposts) {
        goalposts(ellipse, plan, painted, height, budget, m);
    }

    // 8. Aisles up the seat slope, one per two facets.
    if seats {
        mark::together(m, budget, |m, budget| {
            bowl_aisles(ellipse, slope, n, height, painted.concrete, budget, m);
        });
    }

    // 9. Four floodlight masts on the diagonals.
    if has(&p.features, Feature::Floodlights) {
        let mut child = Model::new();
        let half = 0.005 * (w + l) / 2.0;
        for k in 0..4 {
            let angle = PI / 4.0 + k as f32 * PI / 2.0;
            let (sin, cos) = angle.sin_cos();
            let base = [
                centre[0] + 0.95 * radii[0] * cos,
                0.0,
                centre[1] + 0.95 * radii[1] * sin,
            ];
            child.push(post(base, height, half, CONCRETE_COOL));
            let hw = 0.02 * w;
            let hl = 0.02 * l;
            child.push(box_model_as(
                [base[0] - hw, 0.85 * height, base[2] - hl],
                [base[0] + hw, height, base[2] + hl],
                CONCRETE_COOL,
                glowing(CORNER_GLOW),
            ));
            child.lamp([base[0], 0.93 * height, base[2]], LAMP_INDEX);
        }
        m.try_add(budget, child);
    }
}

/// Paints the bowl's field (piece 4) in decals: a pitch or a diamond.
fn bowl_paint(
    p: &Params,
    plan: Plan,
    painted: Roles,
    height: f32,
    budget: &mut Budget,
    m: &mut Model,
) {
    let mut lay = |points: &[[f32; 2]], colour: Colour, m: &mut Model| {
        field_decal(plan, points, BOWL_FIELD, height, colour, budget, m);
    };
    if has(&p.features, Feature::Pitch) {
        let (surround, inner): ([f32; 4], [f32; 4]) = if p.style == Style::Rust {
            ([0.30, 0.24, 0.70, 0.76], [0.36, 0.30, 0.64, 0.70])
        } else {
            ([0.36, 0.30, 0.64, 0.70], [0.385, 0.325, 0.615, 0.675])
        };
        let corners =
            |[ac0, af0, ac1, af1]: [f32; 4]| [[ac0, af0], [ac1, af0], [ac1, af1], [ac0, af1]];
        lay(&corners(surround), painted.dirt, m);
        lay(&corners(inner), painted.field, m);
        let [r0, r1, r2, r3] = corners(inner);
        for (a, b) in [(r0, r1), (r1, r2), (r2, r3), (r3, r0)] {
            if let Some(strip) = strip_corners(a, b, 0.008) {
                lay(&strip, painted.line, m);
            }
        }
    } else if has(&p.features, Feature::Diamond) {
        let half = 0.22 * FRAC_1_SQRT_2;
        // Home plate sits at the back, away from the gate on the `front` side.
        let home = [0.5, 0.22];
        let centre = [0.5, 0.22 + half];
        let outer = diamond_corners(home, centre, half);
        lay(&outer, painted.dirt, m);
        let inner = diamond_corners([0.5, centre[1] - half * 0.68], centre, half * 0.68);
        lay(&inner, painted.field, m);
        for side in [outer[1], outer[3]] {
            let end = [
                home[0] + (side[0] - home[0]) * 2.0,
                home[1] + (side[1] - home[1]) * 2.0,
            ];
            if let Some(strip) = strip_corners(home, end, 0.008) {
                lay(&strip, painted.line, m);
            }
        }
    }
}

/// The height share of a bowl's field.
const BOWL_FIELD: f32 = 0.02;

/// Lays the share-space polygon `points` `(across, along)` as a decal on the level face at
/// height share `h`.
fn field_decal(
    plan: Plan,
    points: &[[f32; 2]],
    h: f32,
    height: f32,
    colour: Colour,
    budget: &mut Budget,
    m: &mut Model,
) {
    let o = plan.point(0.0, 0.0, h, height);
    let toward = |p: [f32; 3]| [p[0] - o[0], p[1] - o[1], p[2] - o[2]];
    // `u` along and `v` across, so that `u` cross `v` points up.
    let frame = FaceFrame {
        o,
        u: toward(plan.point(0.0, 1.0, h, height)),
        v: toward(plan.point(1.0, 0.0, h, height)),
    };
    let ring: Vec<[f32; 2]> = points
        .iter()
        .map(|&[across, along]| [along, across])
        .collect();
    m.try_decal(budget, &frame, 0.001 * height, &ring, colour);
}

/// Goalposts at each field end (the `front` axis, `r` 0.50), in dark red, rising to the
/// top of the box above the bowl's lowered wall.
fn goalposts(
    ellipse: Ellipse,
    plan: Plan,
    painted: Roles,
    height: f32,
    budget: &mut Budget,
    m: &mut Model,
) {
    let half_gap = 0.06 * plan.across_radius();
    let half_post = 0.008 * plan.across_span;
    for sign in [1.0f32, -1.0] {
        let end = [
            ellipse.centre[0] + sign * 0.50 * plan.along_radius() * plan.along_dir[0],
            ellipse.centre[1] + sign * 0.50 * plan.along_radius() * plan.along_dir[1],
        ];
        let post_at = |offset: f32| {
            [
                end[0] + offset * plan.across_dir[0],
                0.02 * height,
                end[1] + offset * plan.across_dir[1],
            ]
        };
        m.try_add(
            budget,
            post_row(
                post_at(-half_gap),
                post_at(half_gap),
                2,
                0.98 * height,
                half_post,
                painted.goal,
            ),
        );
        let bar_a = [post_at(-half_gap)[0], 0.33 * height, post_at(-half_gap)[2]];
        let bar_b = [post_at(half_gap)[0], 0.33 * height, post_at(half_gap)[2]];
        m.try_add(budget, strut(bar_a, bar_b, half_post, painted.goal));
    }
}

/// Aisle stripes painted up the seat slope between `(r_in, h_in)` and `(r_out, h_out)`, one
/// per two facets, each over the ridge between two.
fn bowl_aisles(
    ellipse: Ellipse,
    slope: ((f32, f32), (f32, f32)),
    n: usize,
    height: f32,
    colour: Colour,
    budget: &mut Budget,
    m: &mut Model,
) {
    let ((r_in, h_in), (r_out, h_out)) = slope;
    let slope_h = |r: f32| {
        let t = if (r_out - r_in).abs() > f32::EPSILON {
            ((r - r_in) / (r_out - r_in)).clamp(0.0, 1.0)
        } else {
            0.0
        };
        h_in + (h_out - h_in) * t
    };
    let point = |r: f32, angle: f32| {
        let (sin, cos) = angle.sin_cos();
        [
            ellipse.centre[0] + r * ellipse.radii[0] * cos,
            slope_h(r) * height,
            ellipse.centre[1] + r * ellipse.radii[1] * sin,
        ]
    };
    let r_mid = f32::midpoint(r_in, r_out);
    let delta = 0.006 / r_mid.max(0.01);
    // The two facets fall away from the ridge the stripe is centred on.
    let reach = 0.4 * delta * r_out * ellipse.radii[0].max(ellipse.radii[1]) + 0.05;
    let mut k = 0;
    while k < n {
        let angle = TAU * k as f32 / n as f32;
        mark::quad(
            [
                point(r_in + 0.01, angle - delta),
                point(r_out - 0.01, angle - delta),
                point(r_out - 0.01, angle + delta),
                point(r_in + 0.01, angle + delta),
            ],
            UP,
            reach,
            colour,
            budget,
            m,
        );
        k += 2;
    }
}

/// Builds the floodlight tower into `m`: a tapered pole on a footing, two supports when
/// asked for, then two racks of five lamps each, spending from `budget` in that order.
fn light_tower(p: &Params, bounds: Box3, front: Side, budget: &mut Budget, m: &mut Model) {
    let [_, height, _] = bounds.size();
    let plan = Plan::of_box(bounds, front);
    let foot = 0.068 * plan.across_span;
    let [x, z] = plan.xz(0.5, 0.45);
    let pole = prism(PrismSpec {
        sides: 8,
        top_radius: 0.55,
        phase_radians: 0.0,
        side_shading: SideShading::Faceted,
        bottom_cap: BottomCap::Capped,
    })
    .fit(
        [x - foot, 0.0, z - foot],
        [x + foot, 0.9 * height, z + foot],
    );
    m.try_add(
        budget,
        solid_model_as(pole, CONCRETE_COOL, glowing(POLE_GLOW)),
    );
    // The footing spans the box's depth.
    m.try_add(
        budget,
        plan_box(
            plan,
            (0.38, 0.62),
            (0.0, 1.0),
            (0.0, 0.025),
            height,
            swatch::GREY,
        ),
    );
    if has(&p.features, Feature::Supports) {
        for share in [0.16, 0.84] {
            m.try_add(
                budget,
                strut(
                    plan.point(share, 0.45, 0.012, height),
                    plan.point(0.5, 0.45, 0.34, height),
                    0.45 * foot,
                    CONCRETE_COOL,
                ),
            );
        }
    }
    // Two racks of lamps with sky between them, each a steel back plate and five heads.
    let steel = CONCRETE_COOL.darker(0.3);
    for low in [0.79, 0.902] {
        m.try_add(
            budget,
            plan_box_as(
                plan,
                (0.0, 1.0),
                (0.42, 0.58),
                (low, low + 0.098),
                height,
                steel,
                glowing(PLATE_GLOW),
            ),
        );
        for k in 0..5 {
            let left = 0.012 + 0.2 * k as f32;
            let mut head = plan_box_as(
                plan,
                (left, left + 0.176),
                (0.58, 0.82),
                (low + 0.012, low + 0.086),
                height,
                swatch::WHITE,
                glowing(HEAD_GLOW),
            );
            head.lamp(
                plan.point(left + 0.088, 0.86, low + 0.049, height),
                LAMP_INDEX,
            );
            m.try_add(budget, head);
        }
    }
}

/// The ballfield's paint: track ring, infield, mound and foul lines.
fn ballfield_paint(plan: Plan, painted: Roles, height: f32, budget: &mut Budget, m: &mut Model) {
    // 2. The field paint: track ring, infield, mound and foul lines.
    // The track ring, in twelve quads, in shares of the box.
    let round = |r: f32, k: u8| {
        let (sin, cos) = (TAU * f32::from(k) / 12.0).sin_cos();
        [0.5 + 0.5 * r * cos, 0.5 + 0.5 * r * sin]
    };
    mark::together(m, budget, |m, budget| {
        for k in 0..12u8 {
            let quad = [
                round(0.84, k),
                round(0.94, k),
                round(0.94, k + 1),
                round(0.84, k + 1),
            ];
            field_decal(plan, &quad, BALL_FIELD, height, painted.dirt, budget, m);
        }
    });
    let mut lay = |points: &[[f32; 2]], colour: Colour, m: &mut Model| {
        field_decal(plan, points, BALL_FIELD, height, colour, budget, m);
    };
    let half = 0.26 * FRAC_1_SQRT_2;
    let home = [0.5, 0.90];
    let centre = [0.5, 0.90 - half];
    let outer = diamond_corners(home, centre, half);
    lay(&outer, painted.dirt, m);
    let inner = diamond_corners([0.5, centre[1] + half * 0.68], centre, half * 0.68);
    lay(&inner, painted.field, m);
    let mound: [[f32; 2]; 10] = core::array::from_fn(|k| {
        let (sin, cos) = (TAU * k as f32 / 10.0).sin_cos();
        [centre[0] + 0.015 * cos, centre[1] + 0.015 * sin]
    });
    lay(&mound, painted.dirt, m);
    for side in [outer[1], outer[3]] {
        let end = [
            home[0] + (side[0] - home[0]) * 2.2,
            home[1] + (side[1] - home[1]) * 2.2,
        ];
        if let Some(strip) = strip_corners(home, end, 0.01) {
            lay(&strip, painted.line, m);
        }
    }
}

/// The height share of the ballfield's ground.
const BALL_FIELD: f32 = 0.01;

/// Builds the ballfield into `m`, spending from `budget` in piece order.
fn ballfield(
    p: &Params,
    bounds: Box3,
    front: Side,
    painted: Roles,
    budget: &mut Budget,
    m: &mut Model,
) {
    let [w, height, l] = bounds.size();
    let plan = Plan::of_box(bounds, front);
    let ellipse = Ellipse {
        centre: plan.centre,
        radii: [w / 2.0, l / 2.0],
    };

    // 1. The field slab.
    let ground = m.try_add(
        budget,
        plan_box(
            plan,
            (0.0, 1.0),
            (0.0, 1.0),
            (0.0, 0.01),
            height,
            painted.field,
        ),
    );

    if ground {
        ballfield_paint(plan, painted, height, budget, m);
    }

    // 3. Corner seats: closed triangular wedges at the four corners.
    let corners: [[f32; 2]; 4] = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
    let mut seated = [false; 4];
    for (corner, seat) in corners.into_iter().zip(&mut seated) {
        let e1 = [if corner[0] < 0.5 { 0.25 } else { 0.75 }, corner[1]];
        let e2 = [corner[0], if corner[1] < 0.5 { 0.25 } else { 0.75 }];
        // The wedge foot is inset a hair from the slab's corners and edges, and
        // lifted a hair, so no vertex or edge coincides with the slab's.
        let foot: [[f32; 2]; 3] = [corner, e1, e2].map(|q| {
            [
                q[0] + (0.5 - q[0]).signum() * 0.001,
                q[1] + (0.5 - q[1]).signum() * 0.001,
            ]
        });
        let bottom = [
            plan.point(foot[0][0], foot[0][1], 0.001, height),
            plan.point(foot[1][0], foot[1][1], 0.001, height),
            plan.point(foot[2][0], foot[2][1], 0.001, height),
        ];
        let top = [
            plan.point(corner[0], corner[1], 0.72, height),
            plan.point(e1[0], e1[1], 0.06, height),
            plan.point(e2[0], e2[1], 0.06, height),
        ];
        *seat = m.try_add(budget, solid_model(wedge(bottom, top), painted.seat));
    }

    // 4. An aisle stripe down each corner seat face.
    mark::together(m, budget, |m, budget| {
        for (corner, _) in corners.into_iter().zip(seated).filter(|&(_, seat)| seat) {
            let e1 = [if corner[0] < 0.5 { 0.25 } else { 0.75 }, corner[1]];
            let e2 = [corner[0], if corner[1] < 0.5 { 0.25 } else { 0.75 }];
            let mid = [f32::midpoint(e1[0], e2[0]), f32::midpoint(e1[1], e2[1])];
            let dir = [mid[0] - corner[0], mid[1] - corner[1]];
            let len = (dir[0] * dir[0] + dir[1] * dir[1]).sqrt().max(1e-6);
            let perp = [-dir[1] / len, dir[0] / len];
            let start = [corner[0] + dir[0] * 0.10, corner[1] + dir[1] * 0.10];
            let seat_h = |q: [f32; 2]| {
                0.72 - 0.66 * ((q[0] - corner[0]).abs() / 0.25 + (q[1] - corner[1]).abs() / 0.25)
            };
            let strip = |q: [f32; 2], sign: f32| {
                [q[0] + sign * perp[0] * 0.006, q[1] + sign * perp[1] * 0.006]
            };
            let quad = [
                strip(start, -1.0),
                strip(start, 1.0),
                strip(mid, 1.0),
                strip(mid, -1.0),
            ]
            .map(|q| plan.point(q[0], q[1], seat_h(q), height));
            mark::quad(quad, UP, 0.002 * height, painted.concrete, budget, m);
        }
    });
    // 5. The outfield fence ring, passing under the corner seats.
    let fence = [(0.94, 0.0), (0.95, 0.0), (0.95, 0.10), (0.94, 0.10)];
    let n = facets_for(budget.left());
    m.try_add(
        budget,
        solid_model(ring(ellipse, height, &fence, n), painted.wall),
    );

    // 6. Dugouts either side of the home corner, set into the track.
    for across in [0.34, 0.66] {
        m.try_add(
            budget,
            plan_box(
                plan,
                (across - 0.04, across + 0.04),
                (0.86, 0.90),
                (0.01, 0.05),
                height,
                painted.concrete,
            ),
        );
    }

    // 7. Corner masts, always drawn: the piece reaching h 1.0. A floodlit field's masts stand
    // further in, so their heads stay over it.
    let inset = if has(&p.features, Feature::Floodlights) {
        0.02
    } else {
        0.015
    };
    let mast_points: Vec<[f32; 2]> = corners
        .iter()
        .map(|&[ac, af]| {
            plan.xz(
                ac + if ac < 0.5 { inset } else { -inset },
                af + if af < 0.5 { inset } else { -inset },
            )
        })
        .collect();
    let half_post = 0.005 * w.min(l);
    let mut masts = Model::new();
    for &[x, z] in &mast_points {
        masts.push(post([x, 0.0, z], height, half_post, CONCRETE_COOL));
    }
    m.try_add(budget, masts);

    // 8. Floodlight heads and lamps on the corner masts.
    if has(&p.features, Feature::Floodlights) {
        let mut heads = Model::new();
        for &[x, z] in &mast_points {
            heads.push(box_model_as(
                [x - 0.02 * w, 0.86 * height, z - 0.02 * l],
                [x + 0.02 * w, 0.99 * height, z + 0.02 * l],
                CONCRETE_COOL,
                glowing(CORNER_GLOW),
            ));
            heads.lamp([x, 0.93 * height, z], LAMP_INDEX);
        }
        m.try_add(budget, heads);
    }
}

/// The flat footprint's ring facet count.
const FOOTPRINT_SIDES: usize = 12;

/// A 12-gon disk of radius share `r`, scaled to the box's half extents.
fn footprint_disk(bounds: Box3, r: f32) -> Option<Profile> {
    let [w, _h, l] = bounds.size();
    Profile::ngon(r, FOOTPRINT_SIDES, 0.0)
        .ok()
        .map(|profile| profile.scale([w / 2.0, l / 2.0]))
}

/// Adds the annulus between radius shares `r_inner` and `r_outer` as disjoint convex sector
/// quads, each on its own canvas so no sector splits another.
fn paint_annulus(bounds: Box3, r_inner: f32, r_outer: f32, colour: Colour, child: &mut Model) {
    let (Some(inner), Some(outer)) = (
        footprint_disk(bounds, r_inner),
        footprint_disk(bounds, r_outer),
    ) else {
        return;
    };
    let (inner_points, outer_points) = (inner.points(), outer.points());
    let n = inner_points.len().min(outer_points.len());
    for k in 0..n {
        let next = (k + 1) % n;
        let (Some(&i0), Some(&i1), Some(&o1), Some(&o0)) = (
            inner_points.get(k),
            inner_points.get(next),
            outer_points.get(next),
            outer_points.get(k),
        ) else {
            continue;
        };
        let mut canvas = Canvas::blank(bounds);
        canvas.paint_convex(&[o0, o1, i1, i0], colour);
        child.push(canvas.into_model());
    }
}

/// Builds the flat footprint plan into `m`, spending from `budget`.
fn footprint(p: &Params, bounds: Box3, painted: Roles, budget: &mut Budget, m: &mut Model) {
    let [w, _h, l] = bounds.size();
    let [min_x, _y, min_z] = bounds.min();
    let rim = has(&p.features, Feature::Rim);
    let pitch = has(&p.features, Feature::Pitch);
    let bare = has(&p.features, Feature::Bare);
    let ring = if rim { 0.88 } else { 1.0 };
    let mut child = Model::new();
    if rim {
        paint_annulus(bounds, ring, 1.0, painted.rim, &mut child);
    }
    paint_annulus(bounds, 0.60 * ring, ring, painted.seat, &mut child);
    let floor_colour = if bare || (pitch && p.style == Style::Rust) {
        painted.dirt
    } else {
        painted.field
    };
    let mut canvas = Canvas::blank(bounds);
    if let Some(floor) = footprint_disk(bounds, 0.60 * ring) {
        canvas.paint_profile(&floor, floor_colour);
    }
    if pitch {
        let x0 = min_x + 0.36 * w;
        let x1 = min_x + 0.64 * w;
        let z0 = min_z + 0.30 * l;
        let z1 = min_z + 0.70 * l;
        let rect = [[x0, z0], [x1, z0], [x1, z1], [x0, z1]];
        canvas.paint_convex(&rect, painted.field);
        let outline = [[x0, z0], [x1, z0], [x1, z1], [x0, z1], [x0, z0]];
        let path = Path::new(&outline);
        canvas.strip(
            &path,
            (-0.005, 0.005),
            (0.0, path.total_length()),
            painted.line,
        );
    }
    child.push(canvas.into_model());
    m.try_add(budget, child);
}

/// The stand deck's top height share at depth share `c`.
fn deck_h(c: f32) -> f32 {
    0.06 + (c / 0.898).clamp(0.0, 1.0) * 0.66
}

/// Builds the stand into `m`, spending from `budget` in piece order. `a` runs along
/// the box's long side and `c` from the `front` (field) side to the back: the front
/// edge is full width and the back edge is inset by `e` at each end, so the back wall
/// is the short side and the end walls angle outward toward the open front.
fn stand(bounds: Box3, front: Side, painted: Roles, budget: &mut Budget, m: &mut Model) {
    let [w, height, l] = bounds.size();
    let [min_x, _y, min_z] = bounds.min();
    let [max_x, _y2, max_z] = bounds.max();
    // The long axis the box gives, and the 45-degree end inset e = W / L.
    let (a_is_x, a_span, c_span) = if w >= l { (true, w, l) } else { (false, l, w) };
    // Clamped so a square box still leaves the deck a front edge instead of crossing it.
    let e = if a_span > 0.0 {
        (c_span / a_span).min(0.45)
    } else {
        0.0
    };
    // `c` runs from the front edge: when front points along the c axis, c = 0 is the
    // front edge; otherwise c = 0 is the least edge of the c axis.
    let front_along_c = !matches!(
        (front, a_is_x),
        (Side::E | Side::W, true) | (Side::N | Side::S, false)
    );
    let front_positive = matches!(front, Side::N | Side::E);
    let point = |a: f32, c: f32, h: f32| -> [f32; 3] {
        let a_coord = if a_is_x {
            min_x + a * a_span
        } else {
            min_z + a * a_span
        };
        let c_coord = if front_along_c && front_positive {
            if a_is_x {
                max_z - c * c_span
            } else {
                max_x - c * c_span
            }
        } else if a_is_x {
            min_z + c * c_span
        } else {
            min_x + c * c_span
        };
        if a_is_x {
            [a_coord, h * height, c_coord]
        } else {
            [c_coord, h * height, a_coord]
        }
    };

    // 1. The seat deck: full width at the front, inset by `e` at the back.
    let deck_top = [
        point(0.0, 0.0, 0.06),
        point(1.0, 0.0, 0.06),
        point(1.0 - e, 0.898, 0.72),
        point(e, 0.898, 0.72),
    ];
    let deck_bottom = deck_top.map(|p| [p[0], 0.001 * height, p[2]]);
    let decked = m.try_add(
        budget,
        solid_model(hexa(deck_top, deck_bottom), painted.seat),
    );

    // 2. The back wall, up to the canopy: the short, inset back edge.
    let bw_a = point(e, 0.898, 0.0);
    let bw_b = point(1.0 - e, 1.0, 0.92);
    m.try_add(
        budget,
        box_model(
            [
                bw_a[0].min(bw_b[0]),
                bw_a[1].min(bw_b[1]),
                bw_a[2].min(bw_b[2]),
            ],
            [
                bw_a[0].max(bw_b[0]),
                bw_a[1].max(bw_b[1]),
                bw_a[2].max(bw_b[2]),
            ],
            painted.wall,
        ),
    );

    // 3. End walls along the 45-degree ends, top following the deck + 0.04.
    for left in [true, false] {
        // Plan corners (a, c): the outer diagonal face, then the inner face offset
        // 0.015 toward the stand's middle; mirrored at the right end.
        // The outer face sits 0.008 of the long span inside the deck's diagonal
        // edge, so it never lies in the deck face's plane. The front ends sit
        // at c = 0.015, behind the deck's front face (c = 0), so their front
        // faces never lie in that plane either, while still meeting the deck.
        let corners: [[f32; 2]; 4] = if left {
            [
                [0.008, 0.015],
                [e + 0.008, 0.898],
                [e + 0.015, 0.898],
                [0.015, 0.015],
            ]
        } else {
            [
                [0.992, 0.015],
                [1.0 - e - 0.008, 0.898],
                [1.0 - e - 0.015, 0.898],
                [0.985, 0.015],
            ]
        };
        let top: [[f32; 3]; 4] = corners.map(|[a, c]| point(a, c, deck_h(c) + 0.04));
        let bottom = top.map(|p| [p[0], 0.0, p[2]]);
        m.try_add(budget, solid_model(hexa(top, bottom), painted.wall));
    }

    // 4. The canopy slab; its top at the front reaches h 1.0, its back edge
    // spans the inset back wall and its sides angle outward toward the front.
    // The back edge sits 0.008 inside the back wall's ends, so its corners do not
    // coincide with the wall's top corners while still resting on the wall.
    let canopy_top = [
        point(0.04, 0.49, 1.0),
        point(0.96, 0.49, 1.0),
        point(1.0 - e - 0.008, 1.0, 0.96),
        point(e + 0.008, 1.0, 0.96),
    ];
    let canopy_under = [
        point(0.04, 0.49, 0.96),
        point(0.96, 0.49, 0.96),
        point(1.0 - e - 0.008, 1.0, 0.92),
        point(e + 0.008, 1.0, 0.92),
    ];
    m.try_add(
        budget,
        solid_model(hexa(canopy_top, canopy_under), painted.concrete),
    );

    // 5. Canopy posts from the deck to the canopy underside, spaced across the
    // deck's width at their depth so each stands on the deck under the canopy.
    let mut posts = Model::new();
    let post_left = e * 0.51 / 0.898;
    for frac in [0.25, 0.5, 0.75] {
        let a = post_left + frac * (1.0 - 2.0 * post_left);
        let deck = deck_h(0.51);
        let under = 0.96 - ((0.51 - 0.49) / 0.51) * 0.04;
        posts.push(post(
            point(a, 0.51, deck),
            (under - deck) * height,
            0.004 * a_span,
            painted.concrete,
        ));
    }
    m.try_add(budget, posts);

    // 6. Three aisle stripes down the deck, drawn toward the middle as the deck
    // narrows toward its inset back edge.
    mark::together(m, budget, |m, budget| {
        for a in [0.35, 0.5, 0.65].into_iter().filter(|_| decked) {
            let back_a = 0.5 + (a - 0.5) * (1.0 - 2.0 * e);
            let hw = 0.0075;
            let back_hw = hw * (1.0 - 2.0 * e);
            let quad = [
                point(a - hw, 0.015, deck_h(0.015)),
                point(a + hw, 0.015, deck_h(0.015)),
                point(back_a + back_hw, 0.898, deck_h(0.898)),
                point(back_a - back_hw, 0.898, deck_h(0.898)),
            ];
            mark::quad(quad, UP, 0.002 * height, painted.concrete, budget, m);
        }
    });
}

/// The height share one [`Hairs`] step draws a piece in by.
const HAIR: f32 = 2e-5;

/// Gives each of a stand's pieces its own hair off the top and bottom, so that no two share
/// an edge and every piece stays a closed solid of its own.
#[derive(Debug, Default)]
struct Hairs(u16);

impl Hairs {
    /// The height shares `h` drawn in by the next hair.
    fn trim(&mut self, h: (f32, f32)) -> (f32, f32) {
        let hair = f32::from(self.0) * HAIR;
        self.0 += 1;
        (h.0 + hair, h.1 - hair)
    }
}

/// A side stand's tier top heights as shares of the box, field side first.
const SIDE_TIERS: [f32; 4] = [0.22, 0.47, 0.72, 0.97];

/// A side stand's tier depth, as a share of the depth from the field edge.
const SIDE_TREAD: f32 = 0.225;

/// Builds the side stand into `m`. Depth runs from the `front` (field) edge (0) to the
/// back wall's outer face (1).
fn side_stand(
    p: &Params,
    bounds: Box3,
    front: Side,
    painted: Roles,
    budget: &mut Budget,
    m: &mut Model,
) {
    let [_, height, _] = bounds.size();
    let plan = Plan::of_box(bounds, front);
    let mut hairs = Hairs::default();
    let mut block = |across: (f32, f32), depth: (f32, f32), h: (f32, f32), colour: Colour| {
        let along = (1.0 - depth.1, 1.0 - depth.0);
        plan_box(plan, across, along, hairs.trim(h), height, colour)
    };
    let gallery = has(&p.features, Feature::PressBox);
    let full = [(0.0, 1.0)];
    let split = [(0.0, 0.25), (0.75, 1.0)];
    let top_tier = 3u8;
    let treads = (0u8..).zip(SIDE_TIERS);

    // 1. The seat tiers; a press gallery takes the top tier's middle half.
    let mut tiers = Model::new();
    for (k, top) in treads.clone() {
        let from = f32::from(k) * SIDE_TREAD;
        let depth = (from, from + SIDE_TREAD);
        let shade = if k % 2 == 0 {
            painted.seat
        } else {
            painted.seat_alt
        };
        let spans: &[(f32, f32)] = if gallery && k == top_tier {
            &split
        } else {
            &full
        };
        for &across in spans {
            tiers.push(block(across, depth, (0.0, top), shade));
        }
    }
    let tiered = m.try_add(budget, tiers);

    // 2. The back wall, and the dark doorway proud of its outer face.
    let doorway = has(&p.features, Feature::Doorway);
    let outer = if doorway { 0.99 } else { 1.0 };
    m.try_add(
        budget,
        block((0.0, 1.0), (0.90, outer), (0.0, 1.0), painted.wall),
    );
    if doorway {
        m.try_add(
            budget,
            block((0.462, 0.538), (outer, 1.0), (0.0, 0.36), swatch::BLACK),
        );
    }

    // 3. The press gallery.
    if gallery {
        press_booth(plan, painted, height, budget, m);
    }

    // 4. A pale walkway along the front of each tier behind the first, a hair inside the tier's
    // front and ends.
    for (k, top) in treads.skip(1) {
        let from = f32::from(k) * SIDE_TREAD;
        let spans: &[(f32, f32)] = if gallery && k == top_tier {
            &split
        } else {
            &full
        };
        let mut walkway = Model::new();
        for &across in spans {
            walkway.push(block(
                (across.0 + WALKWAY_HAIR, across.1 - WALKWAY_HAIR),
                (from + WALKWAY_HAIR, from + 0.045),
                (top - 0.015, top + 0.008),
                painted.wall,
            ));
        }
        m.try_add(budget, walkway);
    }

    // 5. Two aisle stripes from the field side up to the top tier's walkway.
    mark::together(m, budget, |m, budget| {
        for across in [0.15, 0.85].into_iter().filter(|_| tiered) {
            for (k, top) in (0..top_tier).zip(SIDE_TIERS) {
                let from = f32::from(k) * SIDE_TREAD;
                // Behind the first, a tier's stripe starts behind its walkway.
                let start = from + if k == 0 { 0.0 } else { 0.045 };
                // The top the tier was drawn at, drawn in by its hair.
                let top = top - f32::from(k) * HAIR;
                let quad = [
                    (across - 0.009, start),
                    (across + 0.009, start),
                    (across + 0.009, from + SIDE_TREAD),
                    (across - 0.009, from + SIDE_TREAD),
                ]
                .map(|(a, depth)| plan.point(a, 1.0 - depth, top, height));
                mark::quad(quad, UP, 0.0002 * height, painted.concrete, budget, m);
            }
        }
    });
}

/// The share of a stand's depth and width its walkways are drawn inside their tiers, so no two
/// faces of two colours lie in one plane.
const WALKWAY_HAIR: f32 = 3e-4;

/// Builds a seat block into `m`, spending from `budget` in piece order.
fn seat_block(bounds: Box3, front: Side, painted: Roles, budget: &mut Budget, m: &mut Model) {
    /// The seat tiers' top share of the box, below the back wall and its coping.
    const TIER_TOP: f32 = 0.86;
    /// The share of the box's depth each seat tier takes.
    const TREAD: f32 = 0.168;
    let [_, height, _] = bounds.size();
    let plan = Plan::of_box(bounds, front);
    // A box in plan shares: `across` and `along` are shares of the box, `h` a height share.
    let sub_box = |across: (f32, f32), along: (f32, f32), h: (f32, f32)| {
        let mut lo = [f32::INFINITY; 3];
        let mut hi = [f32::NEG_INFINITY; 3];
        for a in [across.0, across.1] {
            for l in [along.0, along.1] {
                for y in [h.0, h.1] {
                    let p = plan.point(a, l, y, height);
                    for ((lo_c, hi_c), p_c) in lo.iter_mut().zip(&mut hi).zip(p) {
                        *lo_c = lo_c.min(p_c);
                        *hi_c = hi_c.max(p_c);
                    }
                }
            }
        }
        Box3::try_new(lo, hi).ok()
    };
    // A raked slab between `across` and `along` shares, its top at `h_back` on the back
    // (`along` 0) side and `h_front` on the front side, its bottom on the floor.
    let raked_slab =
        |across: (f32, f32), along: (f32, f32), h_back: f32, h_front: f32, colour: Colour| {
            let top = [
                plan.point(across.0, along.0, h_back, height),
                plan.point(across.1, along.0, h_back, height),
                plan.point(across.1, along.1, h_front, height),
                plan.point(across.0, along.1, h_front, height),
            ];
            let bottom = top.map(|p| [p[0], 0.0, p[2]]);
            solid_model(hexa(top, bottom), colour)
        };

    // 1. The back wall and the coping on top of it, reaching the top of the box at the back.
    // The back wall and the kerb stop a hair inside the coping's and flanks' outer faces.
    let ends = (3e-4, 1.0 - 3e-4);
    let mut back = raked_slab(ends, (0.0, 0.10), 0.94, 0.94, swatch::DARK_WOOD);
    let coping_top = [
        plan.point(0.0, 0.02, 1.0, height),
        plan.point(1.0, 0.02, 1.0, height),
        plan.point(1.0, 0.10, 1.0, height),
        plan.point(0.0, 0.10, 1.0, height),
    ];
    let coping_under = [
        plan.point(0.0, 0.0, 0.93, height),
        plan.point(1.0, 0.0, 0.93, height),
        plan.point(1.0, 0.12, 0.93, height),
        plan.point(0.0, 0.12, 0.93, height),
    ];
    back.push(solid_model(
        hexa(coping_top, coping_under),
        painted.concrete,
    ));
    m.try_add(budget, back);

    // 2. The stepped side walls in warm brown, so neither flank shows the seat colour:
    // a low front length and a taller back length, stepping up at the middle.
    let mut flanks = Model::new();
    for across in [(0.0, 0.055), (0.945, 1.0)] {
        flanks.push(raked_slab(
            across,
            (0.52, 1.0),
            0.50,
            0.20,
            swatch::DARK_WOOD,
        ));
        flanks.push(raked_slab(
            across,
            (0.0, 0.52),
            0.92,
            0.56,
            swatch::DARK_WOOD,
        ));
    }
    m.try_add(budget, flanks);

    // 3. The low olive kerb along the front edge, its front face raked back as it rises.
    let kerb_top = [
        plan.point(ends.0, 0.95, 0.14, height),
        plan.point(ends.1, 0.95, 0.14, height),
        plan.point(ends.1, 0.99, 0.14, height),
        plan.point(ends.0, 0.99, 0.14, height),
    ];
    let kerb_under = [
        plan.point(ends.0, 0.94, 0.0, height),
        plan.point(ends.1, 0.94, 0.0, height),
        plan.point(ends.1, 1.0, 0.0, height),
        plan.point(ends.0, 1.0, 0.0, height),
    ];
    m.try_add(
        budget,
        solid_model(hexa(kerb_top, kerb_under), swatch::OLIVE_DRAB),
    );

    // 4. Five stepped seat tiers between the flanks, rising away from `front`.
    let rise_toward = match front {
        Side::N => Side::S,
        Side::S => Side::N,
        Side::E => Side::W,
        Side::W => Side::E,
    };
    if let Some(seats) = sub_box((0.055, 0.945), (0.10, 0.94), (0.0, TIER_TOP))
        && !m.try_add(budget, tiers(seats, rise_toward, 5, None, painted.seat))
    {
        return;
    }

    // 5. Three lighter concrete aisle stripes painted up the treads, one quad per tread.
    mark::together(m, budget, |m, budget| {
        for centre in [0.28, 0.5, 0.72] {
            for k in 0..5u8 {
                let along_hi = 0.94 - f32::from(k) * TREAD;
                let along_lo = along_hi - TREAD;
                let top = TIER_TOP * f32::from(k + 1) / 5.0;
                let quad = [
                    plan.point(centre - 0.032, along_lo + 0.012, top, height),
                    plan.point(centre + 0.032, along_lo + 0.012, top, height),
                    plan.point(centre + 0.032, along_hi - 0.012, top, height),
                    plan.point(centre - 0.032, along_hi - 0.012, top, height),
                ];
                mark::quad(quad, UP, 0.002 * height, painted.concrete, budget, m);
            }
        }
    });
}

/// The press boxes' glass: a blue-grey outside the water ramp.
const STAND_GLASS: Colour = Colour::hex(0x60_66_88);

/// The press gallery's roof: a weathered-copper green.
const BOOTH_ROOF: Colour = Colour::hex(0x3c_70_50);

/// A closed slab between two `across` shares whose `top` and `bottom` each run from a front
/// to a back `(depth, height share)`, so its faces can rake and slope.
fn raked(
    plan: Plan,
    across: (f32, f32),
    top: [(f32, f32); 2],
    bottom: [(f32, f32); 2],
    height: f32,
    colour: Colour,
) -> Model {
    let ring = |[front, back]: [(f32, f32); 2]| {
        let at = |a: f32, (depth, h): (f32, f32)| plan.point(a, 1.0 - depth, h, height);
        [
            at(across.0, front),
            at(across.1, front),
            at(across.1, back),
            at(across.0, back),
        ]
    };
    solid_model(hexa(ring(top), ring(bottom)), colour)
}

/// The side stand's press gallery: a booth jutting over the seats in front of the back
/// wall, its raked windows and mullions under an overhanging roof that rises to the field.
fn press_booth(plan: Plan, painted: Roles, height: f32, budget: &mut Budget, m: &mut Model) {
    // Hairs of its own, past any the stand's other pieces take.
    let mut hairs = Hairs(64);
    let mut slab =
        |across: (f32, f32), top: [(f32, f32); 2], bottom: [(f32, f32); 2], colour: Colour| {
            let (low, high) = hairs.trim((0.0, 1.0));
            let top = top.map(|(depth, h)| (depth, h - (1.0 - high)));
            let bottom = bottom.map(|(depth, h)| (depth, h + low));
            raked(plan, across, top, bottom, height, colour)
        };
    let middle = (0.25, 0.75);
    // The roof's underside height share at `depth`.
    let eaves = |depth: f32| 0.95 - 0.025 * (depth - 0.57) / 0.33;

    let body = slab(
        middle,
        [(0.645, 0.78), (0.90, 0.78)],
        [(0.645, 0.0), (0.90, 0.0)],
        painted.wall,
    );
    m.try_add(budget, body);
    let glass = slab(
        middle,
        [(0.62, eaves(0.62)), (0.90, eaves(0.90))],
        [(0.645, 0.78), (0.90, 0.78)],
        STAND_GLASS,
    );
    m.try_add(budget, glass.recolour_level(STAND_GLASS, painted.wall));
    let roof = slab(
        (0.23, 0.77),
        [(0.57, 1.0), (0.90, 0.975)],
        [(0.57, eaves(0.57)), (0.90, eaves(0.90))],
        BOOTH_ROOF,
    );
    m.try_add(budget, roof);
    let mut mullions = Model::new();
    for across in [0.255, 0.35, 0.45, 0.55, 0.65, 0.745] {
        mullions.push(slab(
            (across - 0.005, across + 0.005),
            [(0.605, eaves(0.605)), (0.62, eaves(0.62))],
            [(0.63, 0.78), (0.645, 0.78)],
            painted.wall,
        ));
    }
    m.try_add(budget, mullions);
}

/// One joint of an end stand's banks: `(across, depth)` shares on the field edge and on
/// the outer wall.
#[derive(Clone, Copy, Debug)]
struct EndJoint {
    inner: [f32; 2],
    outer: [f32; 2],
}

impl EndJoint {
    /// The `(across, depth)` point at share `f` from the field edge to the wall.
    fn at(self, f: f32) -> [f32; 2] {
        lerp2(self.inner, self.outer, f)
    }

    /// The joint at share `t` of the way to `next`.
    fn toward(self, next: Self, t: f32) -> Self {
        Self {
            inner: lerp2(self.inner, next.inner, t),
            outer: lerp2(self.outer, next.outer, t),
        }
    }
}

/// The point at share `t` from `a` to `b`.
fn lerp2(a: [f32; 2], b: [f32; 2], t: f32) -> [f32; 2] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}

/// One straight bank of an end stand, its heights scaled by `rise`; a notch has no aisles.
#[derive(Clone, Copy, Debug)]
struct Bank {
    from: EndJoint,
    to: EndJoint,
    rise: f32,
    aisles: &'static [f32],
}

/// The end stand's field edge and outer wall: left front, left back, right back, right front.
const END_JOINTS: [EndJoint; 4] = [
    EndJoint {
        inner: [0.28, 0.0],
        outer: [0.0, 0.0],
    },
    EndJoint {
        inner: [0.40, 0.30],
        outer: [0.36, 1.0],
    },
    EndJoint {
        inner: [0.60, 0.30],
        outer: [0.64, 1.0],
    },
    EndJoint {
        inner: [0.72, 0.0],
        outer: [1.0, 0.0],
    },
];

/// The share of a bank's depth where its outer wall starts.
const END_WALL: f32 = 0.86;

/// The banks of an end stand whose wings rise to `wing` of the box.
fn end_banks(low_back: bool, wing: f32) -> Vec<Bank> {
    let [d, c, b, a] = END_JOINTS;
    let bank = |from, to, rise, aisles| Bank {
        from,
        to,
        rise,
        aisles,
    };
    if low_back {
        let (e, f) = (d.toward(c, 0.72), a.toward(b, 0.72));
        vec![
            bank(d, e, wing, &[0.5]),
            bank(e, c, 0.3 * wing, &[]),
            bank(c, b, 0.5 * wing, &[0.25, 0.75]),
            bank(b, f, 0.3 * wing, &[]),
            bank(f, a, wing, &[0.5]),
        ]
    } else {
        vec![
            bank(d, c, wing, &[0.5]),
            bank(c, b, wing, &[0.25, 0.75]),
            bank(b, a, wing, &[0.5]),
        ]
    }
}

/// A closed block over the plan's `(across, depth)` quad `corners`, between height shares `h`.
fn end_block(
    plan: Plan,
    corners: [[f32; 2]; 4],
    h: (f32, f32),
    height: f32,
    colour: Colour,
) -> Model {
    let top = corners.map(|[across, depth]| plan.point(across, 1.0 - depth, h.1, height));
    let bottom = top.map(|p| [p[0], h.0 * height, p[2]]);
    solid_model(hexa(top, bottom), colour)
}

/// The quad of `bank` between depth shares `f` of its own depth.
fn bank_quad(bank: Bank, f: (f32, f32)) -> [[f32; 2]; 4] {
    [
        bank.from.at(f.0),
        bank.to.at(f.0),
        bank.to.at(f.1),
        bank.from.at(f.1),
    ]
}

/// Builds the end stand into `m`: three banks of seats wrapped from one front corner round
/// to the other, the wall outside them, and the field-side floor between them.
fn end_stand(
    p: &Params,
    bounds: Box3,
    front: Side,
    painted: Roles,
    budget: &mut Budget,
    m: &mut Model,
) {
    let [_, height, _] = bounds.size();
    let plan = Plan::of_box(bounds, front);
    let low_back = has(&p.features, Feature::LowBack);
    let press = has(&p.features, Feature::PressBox);
    let masts = has(&p.features, Feature::Masts);
    // Masts reach the top of the box, so the wings stop below it.
    let wing = if masts { 0.94 } else { 1.0 };
    let banks = end_banks(low_back, wing);
    // Three rows of seats behind the floor where the budget covers them and the wall, else two.
    let pieces = |rows: usize| 12 * (banks.len() * (rows + 1) + 1);
    let rows: u8 = if pieces(3) <= budget.left() as usize {
        3
    } else {
        2
    };
    let tread = END_WALL / f32::from(rows);
    let floor = 0.08;
    let top = |row: u8| floor + (0.97 - floor) * f32::from(row) / f32::from(rows);
    let mut hairs = Hairs::default();

    // 1. The floor inside the banks: the field where the back is low, else the lowest seats.
    let [d, c, b, a] = END_JOINTS;
    let (floor_h, floor_colour) = if low_back {
        (0.04, painted.field)
    } else {
        (floor, painted.seat_alt)
    };
    m.try_add(
        budget,
        end_block(
            plan,
            [d.inner, c.inner, b.inner, a.inner],
            hairs.trim((0.0, floor_h)),
            height,
            floor_colour,
        ),
    );

    // 2. The rows of seats, then the wall.
    let mut seated = [false; 3];
    for row in 0..rows {
        let shade = if row % 2 == 0 {
            painted.seat
        } else {
            painted.seat_alt
        };
        let from = f32::from(row) * tread;
        let mut seats = Model::new();
        for &bank in &banks {
            let quad = bank_quad(bank, (from, from + tread));
            let h = hairs.trim((0.0, top(row + 1) * bank.rise));
            seats.push(end_block(plan, quad, h, height, shade));
        }
        if let Some(added) = seated.get_mut(usize::from(row)) {
            *added = m.try_add(budget, seats);
        }
    }
    let mut wall = Model::new();
    for &bank in &banks {
        let quad = bank_quad(bank, (END_WALL, 1.0));
        wall.push(end_block(
            plan,
            quad,
            hairs.trim((0.0, bank.rise)),
            height,
            painted.wall,
        ));
    }
    let walled = m.try_add(budget, wall);
    if walled
        && has(&p.features, Feature::Doorway)
        && let Some(&back) = banks.get(banks.len() / 2)
    {
        let mouth = top(1) * back.rise;
        end_doors(
            plan,
            back,
            low_back,
            mouth,
            painted.wall,
            height,
            &mut hairs,
            budget,
            m,
        );
    }

    // 3. The press box on the back wall, and any masts.
    if press {
        let on = if low_back { 0.5 * wing } else { wing - 0.3 };
        press_box(plan, on, painted, height, &mut hairs, budget, m);
        if masts {
            press_masts(plan, on, painted, height, budget, m);
        }
    }

    // 4. A pale walkway along the front of each row, the outermost first.
    for row in (0..rows).rev() {
        let from = f32::from(row) * tread;
        let mut walkway = Model::new();
        for &bank in &banks {
            let mut inside = bank;
            inside.from = bank.from.toward(bank.to, WALKWAY_HAIR);
            inside.to = bank.to.toward(bank.from, WALKWAY_HAIR);
            let quad = bank_quad(inside, (from + WALKWAY_HAIR, from + 0.05));
            let h = top(row + 1) * bank.rise;
            walkway.push(end_block(
                plan,
                quad,
                hairs.trim((h - 0.015, h + 0.008)),
                height,
                painted.wall,
            ));
        }
        m.try_add(budget, walkway);
    }

    // 5. Aisle stripes across the rows, behind each row's walkway.
    mark::together(m, budget, |m, budget| {
        for &bank in &banks {
            for &share in bank.aisles {
                let ends = [share - 0.018, share + 0.018].map(|t| bank.from.toward(bank.to, t));
                for row in (0..rows).filter(|&row| seated.get(usize::from(row)) == Some(&true)) {
                    let from = f32::from(row) * tread;
                    let h = top(row + 1) * bank.rise;
                    let quad = [
                        (ends[0], from + 0.05),
                        (ends[1], from + 0.05),
                        (ends[1], from + tread),
                        (ends[0], from + tread),
                    ]
                    .map(|(joint, f)| {
                        let [across, depth] = joint.at(f);
                        plan.point(across, 1.0 - depth, h, height)
                    });
                    mark::quad(quad, UP, 0.002 * height, painted.concrete, budget, m);
                }
            }
        }
    });
}

/// The dark openings of an end stand's `back` bank, painted on: `mouth` is the height share of
/// its first row. Where the back is low, a tunnel on a `wall`-coloured facing on the field side,
/// else three gates on the outer wall.
#[expect(
    clippy::too_many_arguments,
    reason = "the bank, its heights, the paint and the model are all caller-chosen"
)]
fn end_doors(
    plan: Plan,
    back: Bank,
    low_back: bool,
    mouth: f32,
    wall: Colour,
    height: f32,
    hairs: &mut Hairs,
    budget: &mut Budget,
    m: &mut Model,
) {
    // A bank's `(across share, depth share f)` at height share `h`.
    let at = |t: f32, f: f32, h: f32| {
        let [across, depth] = back.from.toward(back.to, t).at(f);
        plan.point(across, 1.0 - depth, h, height)
    };
    // `toward` is the depth share the doorway faces.
    let door = |across: (f32, f32),
                (f, toward): (f32, f32),
                h: f32,
                budget: &mut Budget,
                m: &mut Model| {
        let quad = [
            at(across.0, f, 0.0),
            at(across.1, f, 0.0),
            at(across.1, f, h),
            at(across.0, f, h),
        ];
        let (from, to) = (at(across.0, f, 0.0), at(across.0, toward, 0.0));
        let out = [to[0] - from[0], 0.0, to[2] - from[2]];
        mark::quad(quad, out, 0.0002 * height, swatch::BLACK, budget, m);
    };
    if low_back {
        let quad = [
            back.from.at(-0.006),
            back.to.at(-0.006),
            back.to.at(0.0),
            back.from.at(0.0),
        ];
        if !m.try_add(
            budget,
            end_block(plan, quad, hairs.trim((0.0, mouth)), height, wall),
        ) {
            return;
        }
        door((0.38, 0.62), (-0.006, -1.0), 0.85 * mouth, budget, m);
    } else {
        mark::together(m, budget, |m, budget| {
            for share in [0.36, 0.5, 0.64] {
                door((share - 0.045, share + 0.045), (1.0, 2.0), 0.28, budget, m);
            }
        });
    }
}

/// The end stand's press box standing at height share `on` at the back: pale body, glass
/// and roof.
fn press_box(
    plan: Plan,
    on: f32,
    painted: Roles,
    height: f32,
    hairs: &mut Hairs,
    budget: &mut Budget,
    m: &mut Model,
) {
    let mut block = |across: (f32, f32), depth: (f32, f32), h: (f32, f32), colour: Colour| {
        plan_box(
            plan,
            across,
            (1.0 - depth.1, 1.0 - depth.0),
            hairs.trim(h),
            height,
            colour,
        )
    };
    let mut body = block(
        (0.39, 0.61),
        (0.84, 1.0),
        (on - 0.05, on + 0.08),
        painted.wall,
    );
    let glass = block(
        (0.39, 0.61),
        (0.84, 1.0),
        (on + 0.08, on + 0.18),
        STAND_GLASS,
    );
    body.push(glass.recolour_level(STAND_GLASS, painted.wall));
    body.push(block(
        (0.38, 0.62),
        (0.82, 1.0),
        (on + 0.18, on + 0.22),
        painted.concrete.darker(0.35),
    ));
    m.try_add(budget, body);
}

/// The two masts from the roof of the press box standing at height share `on` to the top of
/// the box.
fn press_masts(
    plan: Plan,
    on: f32,
    painted: Roles,
    height: f32,
    budget: &mut Budget,
    m: &mut Model,
) {
    let mut masts = Model::new();
    for across in [0.44, 0.56] {
        let foot = plan.point(across, 0.09, on + 0.22, height);
        let tall = (1.0 - on - 0.22) * height;
        masts.push(post(
            foot,
            tall,
            0.0013 * plan.across_span,
            painted.concrete,
        ));
    }
    m.try_add(budget, masts);
}

/// The arena's maroon roof.
const ARENA_ROOF: Colour = Colour::rgb(90, 24, 40);
/// The corners round the arena.
const ARENA_SIDES: u8 = 16;
/// The arena drum's radius, a share of the box.
const ARENA_DRUM: f32 = 0.44;

/// The angle of arena corner `k` from `+x`, half a facet round so a facet faces each axis.
fn arena_turn(k: u8) -> f32 {
    (f32::from(k) + 0.5) * TAU / f32::from(ARENA_SIDES)
}

/// The point at radius `r` (a share of the box) and height share `h`, `turn` radians from `+x`.
fn round_point(bounds: Box3, r: f32, h: f32, turn: f32) -> [f32; 3] {
    let (sin, cos) = turn.sin_cos();
    bounds.point_at([0.5 + r * cos, h, 0.5 + r * sin])
}

/// The arena's ring of corners at radius `r` and height share `h`.
fn arena_ring(bounds: Box3, r: f32, h: f32) -> Vec<[f32; 3]> {
    Round {
        axis: Axis::Y,
        centre: bounds.point_at([0.5, h, 0.5]),
        radii: [bounds.width(), bounds.length()],
        sides: usize::from(ARENA_SIDES),
        turn: 0.5,
    }
    .ring(0.0, r)
}

/// The closed faceted solid through `rings`.
fn faceted(rings: &[Vec<[f32; 3]>]) -> Model {
    Solid::loft(rings, Caps::Both, SideShading::Faceted)
        .map_or_else(|_| Model::new(), |solid| solid_model(solid, ARENA_ROOF))
}

/// A closed round band of radius `r` over the height shares `h`.
fn band(bounds: Box3, r: f32, h: [f32; 2], colour: Colour, look: Look) -> Model {
    let rings = [arena_ring(bounds, r, h[0]), arena_ring(bounds, r, h[1])];
    let mut model = Model::new();
    if let Ok(solid) = Solid::loft(&rings, Caps::Both, SideShading::Faceted) {
        model.add(solid, colour, look);
    }
    model
}

/// A round hall: the drum, its dome and eave, then the four doors, the glazed band and the dome's
/// ribs, so a short budget keeps the outline.
fn arena(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    /// The `(radius, height)` rings of the dome, from the eave up.
    const DOME: [[f32; 2]; 3] = [[0.455, 0.611], [0.36, 0.798], [0.21, 0.917]];
    const APEX: f32 = 0.966;
    m.try_add(
        budget,
        band(bounds, ARENA_DRUM, [0.0, 0.552], CONCRETE_COOL, Look::Flat),
    );
    let mut dome: Vec<_> = DOME
        .iter()
        .map(|&[r, h]| arena_ring(bounds, r, h))
        .collect();
    dome.push(vec![
        bounds.point_at([0.5, APEX, 0.5]);
        usize::from(ARENA_SIDES)
    ]);
    m.try_add(budget, faceted(&dome));
    m.try_add(
        budget,
        band(bounds, 0.47, [0.552, 0.611], WALL_STONE, Look::Flat),
    );
    // The drum's apothem, where the doors stand.
    let wall = ARENA_DRUM * (PI / f32::from(ARENA_SIDES)).cos();
    for front in [Side::N, Side::S, Side::E, Side::W] {
        let plan = Plan::of_box(bounds, front);
        // Plan shares run from the far edge (0) to the `front` edge (1).
        let slab = |half: f32, to: f32, h: [f32; 2], colour: Colour| {
            let from = 0.5 + wall - 0.01;
            paint_slab(
                plan,
                &[
                    [0.5 - half, from],
                    [0.5 + half, from],
                    [0.5 + half, to],
                    [0.5 - half, to],
                ],
                h[0],
                h[1],
                bounds.height(),
                colour,
            )
        };
        let mut door = slab(0.06, 0.5 + wall + 0.008, [0.0, 0.237], swatch::ROOF_BROWN);
        door.push(slab(0.085, 1.0, [0.256, 0.306], ARENA_ROOF));
        m.try_add(budget, door);
    }
    m.try_add(
        budget,
        band(
            bounds,
            ARENA_DRUM + 0.004,
            [0.335, 0.473],
            swatch::GLASS,
            Look::Flat,
        ),
    );
    // A rib up every other corner of the dome.
    for k in (0..ARENA_SIDES).step_by(2) {
        let angle = arena_turn(k);
        let across = [-angle.sin(), 0.0, angle.cos()];
        let half = 0.006 * bounds.width();
        let mut points: Vec<[f32; 3]> = DOME
            .iter()
            .map(|&[r, h]| round_point(bounds, r, h + 0.01, angle))
            .collect();
        points.push(bounds.point_at([0.5, APEX + 0.01, 0.5]));
        let mut rib = Model::new();
        for pair in points.windows(2) {
            let &[a, b] = pair else { continue };
            rib.add(Solid::beam(a, b, across, half), CONCRETE_COOL, Look::Flat);
        }
        m.try_add(budget, rib);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_overlap::tri_overlap_2d;
    use crate::testing::{
        CheckOpts, RecipeCase, RowSite, check_recipe, check_rows, materials_in, recipe_case,
        row_mesh,
    };
    use std::collections::HashSet;
    use stunt_core::contracts::Activation;
    use stunt_core::world::OpenModelMesh;

    /// The ballfield row of the sample.
    const BALLFIELD_ROW: &str = r#"{ kind = "ballfield", style = "blue", front = "n" }"#;
    /// The bowl row of the sample.
    const BOWL_ROW: &str = r#"{ kind = "bowl", style = "blue", front = "s", features = ["gate", "goalposts", "diamond", "floodlights"] }"#;
    /// The stand row of the sample.
    const STAND_ROW: &str = r#"{ kind = "stand", style = "blue", front = "w" }"#;
    /// The ballfield row with floodlights.
    const BALLFIELD_FLOODLIGHTS_ROW: &str =
        r#"{ kind = "ballfield", style = "blue", front = "n", features = ["floodlights"] }"#;
    /// The bowl row with a gate.
    const BOWL_GATE_ROW: &str =
        r#"{ kind = "bowl", style = "blue", front = "s", features = ["gate"] }"#;
    /// The bowl row with a rim.
    const BOWL_RIM_ROW: &str = r#"{ kind = "bowl", style = "blue", features = ["rim"] }"#;
    /// The stand row facing east.
    const STAND_EAST_ROW: &str = r#"{ kind = "stand", style = "blue", front = "e" }"#;
    /// The stand row facing north.
    const STAND_NORTH_ROW: &str = r#"{ kind = "stand", style = "blue", front = "n" }"#;
    /// The rust bowl row with a pitch.
    const BOWL_RUST_PITCH_ROW: &str = r#"{ kind = "bowl", style = "rust", features = ["pitch"] }"#;
    /// The blue bare footprint row.
    const FOOTPRINT_BARE_ROW: &str =
        r#"{ kind = "footprint", style = "blue", features = ["bare"] }"#;
    /// The rust footprint row with a rim and a pitch.
    const FOOTPRINT_RIM_PITCH_ROW: &str =
        r#"{ kind = "footprint", style = "rust", features = ["rim", "pitch"] }"#;

    /// A floodlight tower with its lamps to the north.
    const LIGHT_TOWER_ROW: &str = r#"{ kind = "light_tower", front = "n" }"#;
    /// A floodlight tower with struts bracing its pole.
    const LIGHT_TOWER_SUPPORTS_ROW: &str =
        r#"{ kind = "light_tower", front = "n", features = ["supports"] }"#;

    /// The football stadium's side stands (#2689).
    const SIDE_PRESS_DOORWAY_ROW: &str = r#"{ kind = "side_stand", style = "rust", front = "e", features = ["press_box", "doorway"] }"#;
    const SIDE_PRESS_ROW: &str =
        r#"{ kind = "side_stand", style = "rust", front = "w", features = ["press_box"] }"#;
    const SIDE_DOORWAY_ROW: &str =
        r#"{ kind = "side_stand", style = "rust", front = "e", features = ["doorway"] }"#;
    const SIDE_ROW: &str = r#"{ kind = "side_stand", style = "rust", front = "w" }"#;
    /// Its end stands.
    const END_LOW_PRESS_ROW: &str = r#"{ kind = "end_stand", style = "rust", front = "s", features = ["low_back", "press_box", "masts", "doorway"] }"#;
    const END_LOW_PRESS_FAR_ROW: &str = r#"{ kind = "end_stand", style = "rust", front = "s", features = ["low_back", "press_box"] }"#;
    const END_LOW_ROW: &str =
        r#"{ kind = "end_stand", style = "rust", front = "s", features = ["low_back"] }"#;
    const END_ROW: &str = r#"{ kind = "end_stand", style = "rust", front = "n" }"#;
    const ARENA_ROW: &str = r#"{ kind = "arena" }"#;
    /// A seat block with no side named, so it fronts north (+z).
    const SEAT_BLOCK_ROW: &str = r#"{ kind = "seat_block" }"#;
    const SEAT_BLOCK_RUST_ROW: &str = r#"{ kind = "seat_block", style = "rust", front = "s" }"#;
    const END_GATES_ROW: &str =
        r#"{ kind = "end_stand", style = "rust", front = "n", features = ["doorway"] }"#;

    /// Asserts that `colour` has `count` triangles in `mesh`, all glowing `glow` at night alone.
    fn glows(mesh: &OpenModelMesh, colour: Colour, count: usize, glow: [u8; 3]) {
        let found = materials_in(mesh, colour);
        assert_eq!(found.len(), count, "{colour:?}");
        for (_, _, material) in found {
            assert_eq!(material, EmissiveMaterial::night(glow), "{colour:?}");
            assert_eq!(material.activation, Activation::NightGated);
        }
    }

    /// A floodlit mesh's mast heads: four boxes of twelve triangles.
    fn corner_heads(mesh: &OpenModelMesh) -> usize {
        materials_in(mesh, CONCRETE_COOL)
            .iter()
            .filter(|(_, _, material)| *material == EmissiveMaterial::night(CORNER_GLOW))
            .count()
    }

    #[test]
    fn a_light_tower_glows_at_night_on_its_heads_racks_and_pole() {
        let mesh = row_mesh::<Stadium>(LIGHT_TOWER_ROW, [12.0, 30.0, 3.0], 1, 2000);
        // Ten lamp heads and two back plates are boxes; the pole is an eight-sided frustum.
        glows(&mesh, swatch::WHITE, 120, HEAD_GLOW);
        glows(&mesh, CONCRETE_COOL.darker(0.3), 24, PLATE_GLOW);
        glows(&mesh, CONCRETE_COOL, 28, POLE_GLOW);
        let footing = materials_in(&mesh, swatch::GREY);
        assert!(!footing.is_empty() && footing.iter().all(|(_, slot, _)| *slot == 0));
    }

    #[test]
    fn floodlight_masts_glow_at_night_and_nothing_else_on_a_field_does() {
        let size = [120.0, 20.0, 100.0];
        for (lit, dark) in [
            (BOWL_ROW, BOWL_GATE_ROW),
            (BALLFIELD_FLOODLIGHTS_ROW, BALLFIELD_ROW),
        ] {
            let mesh = row_mesh::<Stadium>(lit, size, 1, 2000);
            assert_eq!(corner_heads(&mesh), 48, "{lit}");
            let glowing = mesh.materials.slots().filter(|m| m.strength > 0.0);
            assert_eq!(glowing.count(), 1, "{lit}");
            assert!(
                row_mesh::<Stadium>(dark, size, 1, 2000)
                    .materials
                    .is_empty()
            );
        }
    }

    /// The `(front fraction, across fraction, height share)` of every corner of `mesh`.
    fn shares(mesh: &OpenModelMesh, size: [f32; 3], front: Side) -> Vec<[f32; 3]> {
        let across = match front {
            Side::N | Side::S => 0,
            Side::E | Side::W => 2,
        };
        mesh.triangles
            .iter()
            .flat_map(|(corners, _)| corners)
            .map(|&p| {
                [
                    front_fraction(p, size, front),
                    fraction(p, size, across),
                    p[1] / size[1],
                ]
            })
            .collect()
    }

    /// An end stand of `features` fronting `front`, built unstretched at its game size.
    fn end_shares(front: Side, features: &[Feature], budget: u32) -> Vec<[f32; 3]> {
        let size = [128.0, 15.0, 26.0];
        let mut params = plain(Kind::EndStand, front);
        params.style = Style::Rust;
        params.features = features.to_vec();
        shares(&exact_mesh(&params, &site(size, budget)), size, front)
    }

    /// The highest height share among the corners `keep` takes.
    fn highest(corners: &[[f32; 3]], keep: impl Fn(&[f32; 3]) -> bool) -> f32 {
        corners
            .iter()
            .filter(|c| keep(c))
            .map(|c| c[2])
            .fold(0.0, f32::max)
    }

    #[test]
    fn a_stands_end_walls_do_not_overlap_the_deck_diagonal() {
        // a along x (20 m), c along z from the front (9 m), so e = 0.45.
        let size = [20.0, 10.0, 9.0];
        let params = plain(Kind::Stand, Side::S);
        let mesh = exact_mesh(&params, &site(size, 2000));
        let mut near_triangles = 0;
        let mut coplanar_triangles = 0;
        for (index, (corners, _)) in mesh.triangles.iter().enumerate() {
            let Some(colours) = mesh.corner_colours.get(index) else {
                continue;
            };
            if !colours.iter().all(|c| *c == WALL_STONE.0) {
                continue;
            }
            let shares: Vec<[f32; 3]> = corners
                .iter()
                .map(|&p| {
                    [
                        (p[0] + size[0] / 2.0) / size[0],
                        (p[2] + size[2] / 2.0) / size[2],
                        p[1] / size[1],
                    ]
                })
                .collect();
            // A triangle is in a diagonal plane only when every corner is on
            // the same side's line (the back wall's front face touches both
            // lines at its corners without lying in either plane).
            let on_side = |s: [f32; 3], left: bool, tol: f32| {
                let a_diag = 0.45 * s[1] / 0.898;
                let line = if left { a_diag } else { 1.0 - a_diag };
                (s[0] - line).abs() < tol
            };
            for left in [true, false] {
                if shares.iter().all(|&s| on_side(s, left, 0.012)) {
                    near_triangles += 1;
                }
                if shares.iter().all(|&s| on_side(s, left, 0.002)) {
                    coplanar_triangles += 1;
                }
            }
        }
        assert!(near_triangles > 0, "no end-wall diagonal triangles found");
        assert_eq!(
            coplanar_triangles, 0,
            "end wall shares the deck's diagonal plane"
        );
    }

    #[test]
    fn a_stand_has_no_coplanar_colour_overlap_on_its_front_plane() {
        type FrontPlaneTri = ([[f32; 2]; 3], [u8; 3], [f32; 3]);
        for front in [Side::S, Side::N, Side::E, Side::W] {
            let size = match front {
                Side::S | Side::N => [20.0, 10.0, 9.0],
                Side::E | Side::W => [9.0, 10.0, 20.0],
            };
            let mesh = exact_mesh(&plain(Kind::Stand, front), &site(size, 2000));
            let across_axis = match front {
                Side::N | Side::S => 0,
                Side::E | Side::W => 2,
            };
            // Triangles lying in the deck's front plane, the box's front edge, as
            // (across, height) shares.
            let mut plane: Vec<FrontPlaneTri> = Vec::new();
            for (index, (corners, _)) in mesh.triangles.iter().enumerate() {
                if corners
                    .iter()
                    .all(|&p| (front_fraction(p, size, front) - 1.0).abs() < 1e-3)
                {
                    let colour = mesh
                        .corner_colours
                        .get(index)
                        .and_then(|c| c.first().copied())
                        .unwrap_or([0, 0, 0]);
                    let pts = corners.map(|p| [fraction(p, size, across_axis), p[1] / size[1]]);
                    plane.push((pts, colour, facet(*corners)));
                }
            }
            assert!(
                plane.iter().any(|(_, c, _)| *c == SEAT_BLUE.0),
                "{front:?}: no seat deck front in the front plane"
            );
            for i in 0..plane.len() {
                for j in (i + 1)..plane.len() {
                    let (a, ca, na) = &plane[i];
                    let (b, cb, nb) = &plane[j];
                    if ca == cb {
                        continue;
                    }
                    let la = dot(*na, *na).sqrt().max(1e-12);
                    let lb = dot(*nb, *nb).sqrt().max(1e-12);
                    if dot(*na, *nb) / (la * lb) < 0.999 {
                        continue;
                    }
                    let area = tri_overlap_2d(*a, *b);
                    assert!(
                        area <= 1e-6,
                        "{front:?}: triangles {i} {ca:?} and {j} {cb:?} overlap {area} on the front plane"
                    );
                }
            }
        }
    }

    #[test]
    fn an_end_stand_is_widest_on_its_front_and_rises_away_from_it() {
        for front in [Side::N, Side::S] {
            for budget in [200, 700] {
                let corners = end_shares(front, &[], budget);
                let span = |near: f32| {
                    let at: Vec<f32> = corners
                        .iter()
                        .filter(|c| (c[0] - near).abs() < 1e-3)
                        .map(|c| c[1])
                        .collect();
                    at.iter().copied().fold(f32::MIN, f32::max)
                        - at.iter().copied().fold(f32::MAX, f32::min)
                };
                assert!(span(1.0) > 0.99, "{front:?}: front width {}", span(1.0));
                assert!(span(0.0) < 0.4, "{front:?}: back width {}", span(0.0));
                let field = highest(&corners, |c| c[0] > 0.75 && (c[1] - 0.5).abs() < 0.15);
                let back = highest(&corners, |c| c[0] < 0.2);
                assert!(field < 0.6, "{front:?}: field-side middle at {field}");
                assert!((back - 1.0).abs() < 1e-3, "{front:?}: back at {back}");
            }
        }
    }

    #[test]
    fn a_low_back_leaves_the_wings_higher_than_the_back() {
        for budget in [200, 950] {
            let corners = end_shares(Side::S, &[Feature::LowBack], budget);
            let wings = highest(&corners, |c| (c[1] - 0.5).abs() > 0.3);
            let back = highest(&corners, |c| c[0] < 0.15 && (c[1] - 0.5).abs() < 0.15);
            assert!((wings - 1.0).abs() < 1e-3, "wings at {wings}");
            assert!((back - 0.5).abs() < 1e-2, "back at {back}");
        }
        // A press box alone leaves the wings at the top of the box.
        let corners = end_shares(Side::S, &[Feature::LowBack, Feature::PressBox], 950);
        let wings = highest(&corners, |c| (c[1] - 0.5).abs() > 0.3);
        assert!((wings - 1.0).abs() < 1e-3, "wings at {wings}");
        // With masts the wings stop short of them, and they reach the top.
        let features = [Feature::LowBack, Feature::PressBox, Feature::Masts];
        let corners = end_shares(Side::S, &features, 950);
        let wings = highest(&corners, |c| (c[1] - 0.5).abs() > 0.3);
        let middle = highest(&corners, |c| c[0] < 0.15 && (c[1] - 0.5).abs() < 0.15);
        assert!((wings - 0.94).abs() < 1e-3, "wings at {wings}");
        assert!((middle - 1.0).abs() < 1e-3, "masts at {middle}");
    }

    /// The stands meet, and the near end switches to its far rows, at one rim height.
    #[test]
    fn every_stand_row_has_its_rim_level_in_metres() {
        let pack: toml::Value = toml::from_str(include_str!(
            "../../../../../data/open/packs/stunt-gen/stadium.toml"
        ))
        .unwrap();
        let shapes = include_str!("../../../../../data/open/shapes.csv");
        let rows = pack.get("recipe").and_then(toml::Value::as_array).unwrap();
        let mut seen = 0;
        for row in rows {
            let params: Params = row.get("params").cloned().unwrap().try_into().unwrap();
            if !matches!(params.kind, Kind::SideStand | Kind::EndStand) {
                continue;
            }
            let id = row.get("id").and_then(toml::Value::as_integer).unwrap();
            let key = format!("0x{id:04X},");
            let line = shapes.lines().find(|l| l.starts_with(&key)).unwrap();
            let cells: Vec<&str> = line.split(',').collect();
            let num = |i: usize| cells.get(i).and_then(|c| c.parse::<f32>().ok()).unwrap();
            let size = [num(5) - num(2), num(6) - num(3), num(7) - num(4)];
            let tris = cells.get(15).and_then(|c| c.parse().ok()).unwrap();
            let near = cells.get(16).and_then(|c| c.parse().ok()).unwrap();
            let front = params.front.unwrap();
            let mesh = exact_mesh(&params, &site(size, budget(tris, near)));
            let rim = highest(&shares(&mesh, size, front), |c| (c[1] - 0.5).abs() > 0.3);
            let metres = rim * size[1];
            assert!((metres - 15.0).abs() < 0.05, "{key} rim at {metres} m");
            seen += 1;
        }
        assert_eq!(seen, 10);
    }

    #[test]
    fn a_press_gallery_juts_over_the_seats_under_its_own_roof() {
        let size = [48.0, 15.0, 81.0];
        let params = Params {
            features: vec![Feature::PressBox],
            ..plain(Kind::SideStand, Side::E)
        };
        let mesh = exact_mesh(&params, &site(size, 300));
        let roof: Vec<[f32; 3]> = mesh
            .triangles
            .iter()
            .zip(&mesh.corner_colours)
            .filter(|(_, colours)| colours.contains(&BOOTH_ROOF.0))
            .flat_map(|((corners, _), _)| corners.iter().copied())
            .collect();
        // Forward of the top tier's front, which stands at depth share 0.675.
        let depth = |p: &[f32; 3]| 1.0 - front_fraction(*p, size, Side::E);
        assert!(roof.iter().any(|p| depth(p) < 0.6), "{roof:?}");
        // The whole stand fits the smaller of the two rows' budgets, aisle stripes and all.
        assert_eq!(mesh.triangles.len(), 240);
        assert_eq!(mesh.decals, 12);
    }

    #[test]
    fn a_side_stand_fills_its_front_corners_and_backs_onto_a_wall() {
        for front in [Side::E, Side::W] {
            let size = [48.0, 15.0, 81.0];
            let mesh = exact_mesh(&plain(Kind::SideStand, front), &site(size, 200));
            let corners = shares(&mesh, size, front);
            for across in [0.0, 1.0] {
                assert!(
                    corners
                        .iter()
                        .any(|c| (c[0] - 1.0).abs() < 1e-3 && (c[1] - across).abs() < 1e-3),
                    "{front:?}: no front corner at across {across}"
                );
            }
            let field = highest(&corners, |c| c[0] > 0.9);
            let back = highest(&corners, |c| c[0] < 0.05);
            assert!(field < 0.3, "{front:?}: field side at {field}");
            assert!((back - 1.0).abs() < 1e-3, "{front:?}: back wall at {back}");
        }
    }

    #[test]
    fn an_end_stand_opens_its_gates_outward_and_its_tunnel_to_the_field() {
        let size = [128.0, 15.0, 26.0];
        let openings = |features: &[Feature]| {
            let mut params = plain(Kind::EndStand, Side::S);
            params.features = features.to_vec();
            let mesh = exact_mesh(&params, &site(size, 950));
            mesh.triangles
                .iter()
                .zip(&mesh.corner_colours)
                .filter(|(_, colours)| colours.contains(&swatch::BLACK.0))
                .flat_map(|((corners, _), _)| corners)
                .map(|&p| front_fraction(p, size, Side::S))
                .collect::<Vec<_>>()
        };
        assert!(openings(&[]).is_empty(), "no doorway, no opening");
        let gates = openings(&[Feature::Doorway]);
        assert!(
            !gates.is_empty() && gates.iter().all(|f| *f < 0.02),
            "{gates:?}"
        );
        let tunnel = openings(&[Feature::Doorway, Feature::LowBack]);
        assert!(
            !tunnel.is_empty() && tunnel.iter().all(|f| (0.6..0.8).contains(f)),
            "{tunnel:?}"
        );
    }

    #[test]
    fn a_stand_names_only_its_own_features() {
        for (kind, refused) in [
            (Kind::SideStand, Feature::LowBack),
            (Kind::EndStand, Feature::Supports),
            (Kind::Bowl, Feature::PressBox),
            (Kind::SideStand, Feature::Masts),
        ] {
            let mut params = plain(kind, Side::S);
            params.features = vec![refused];
            assert!(Stadium::check(&params).is_err(), "{kind:?} {refused:?}");
        }
        let mut params = plain(Kind::EndStand, Side::S);
        params.features = vec![Feature::Masts];
        assert!(Stadium::check(&params).is_err(), "masts with no press box");
    }

    #[test]
    fn a_short_budget_arena_keeps_its_drum_dome_and_eave() {
        let size = [60.0, 14.64, 60.0];
        let params = plain(Kind::Arena, Side::S);
        let full = exact_mesh(&params, &site(size, 2000));
        let far = exact_mesh(&params, &site(size, 220));
        assert!(far.triangles.len() < full.triangles.len());
        assert!(far.triangles.len() <= 220);
        for mesh in [&full, &far] {
            let top = mesh
                .triangles
                .iter()
                .flat_map(|(corners, _)| corners)
                .map(|p| p[1])
                .fold(0.0, f32::max);
            assert!(top > 0.95 * size[1], "the dome is drawn");
        }
    }

    #[test]
    fn stadium_fills_its_box_within_its_budget() {
        let cases = [
            recipe_case("ballfield-0265", BALLFIELD_FLOODLIGHTS_ROW),
            recipe_case("ballfield-0266", BALLFIELD_ROW),
            recipe_case("bowl-0269", BOWL_ROW),
            recipe_case("bowl-026A", BOWL_GATE_ROW),
            recipe_case("bowl-026B", BOWL_RIM_ROW),
            recipe_case("stand-026C", STAND_ROW),
            recipe_case("stand-026D", STAND_ROW),
            recipe_case("stand-026E", STAND_EAST_ROW),
            recipe_case("stand-026F", STAND_ROW),
            recipe_case("stand-0270", STAND_NORTH_ROW),
            recipe_case("stand-0271", STAND_NORTH_ROW),
            recipe_case("bowl-0376", BOWL_RUST_PITCH_ROW),
            recipe_case("arena-0219", ARENA_ROW),
        ];
        check_recipe::<Stadium>(
            &cases,
            &[
                (351, 1),
                (177, 0),
                (82, 0),
                (42, 0),
                (18, 0),
                (42, 1),
                (16, 0),
                (42, 1),
                (16, 0),
                (42, 1),
                (16, 0),
                (26, 0),
                (226, 1),
            ],
            CheckOpts {
                fit: Stadium::FIT,
                closed_solids: true,
                allow_empty: false,
            },
        );
        // Their rows' boxes: a made-up box of another shape is not one a light tower, side stand
        // or end stand stands in.
        let tower: &[RowSite] = &[([7.8, 19.5, 1.8], (56, 2)), ([7.8, 19.5, 1.8], (24, 0))];
        let side: &[RowSite] = &[
            ([48.0, 15.0, 81.24], (36, 1)),
            ([48.0, 15.0, 80.0], (16, 0)),
        ];
        let end_near: &[RowSite] = &[([128.0, 15.94, 26.85], (95, 1))];
        let end_back: &[RowSite] = &[
            ([128.0, 15.0, 39.06], (70, 1)),
            ([128.0, 15.0, 39.06], (58, 0)),
        ];
        check_rows::<Stadium>(
            &[
                (recipe_case("light-tower-0650", LIGHT_TOWER_ROW), tower),
                (
                    recipe_case("light-tower-064E", LIGHT_TOWER_SUPPORTS_ROW),
                    tower,
                ),
                (recipe_case("side-stand-0378", SIDE_PRESS_DOORWAY_ROW), side),
                (recipe_case("side-stand-0379", SIDE_PRESS_ROW), side),
                (recipe_case("side-stand-0380", SIDE_DOORWAY_ROW), side),
                (recipe_case("side-stand-0381", SIDE_ROW), side),
                (recipe_case("end-stand-037A", END_LOW_PRESS_ROW), end_near),
                (recipe_case("end-stand-037B", END_GATES_ROW), end_back),
                (
                    recipe_case("end-stand-0382", END_LOW_PRESS_FAR_ROW),
                    &[([128.0, 15.0, 26.85], (71, 0))],
                ),
                (
                    recipe_case("end-stand-0383", END_LOW_ROW),
                    &[([128.0, 15.0, 26.85], (18, 0))],
                ),
                (recipe_case("end-stand-0384", END_GATES_ROW), end_back),
                (
                    recipe_case("end-stand-0385", END_ROW),
                    &[([128.0, 15.0, 39.06], (10, 0))],
                ),
            ],
            CheckOpts {
                fit: Stadium::FIT,
                closed_solids: true,
                allow_empty: false,
            },
        );
        let flat_cases = [
            RecipeCase {
                flat: true,
                ..recipe_case("footprint-021D", FOOTPRINT_BARE_ROW)
            },
            RecipeCase {
                flat: true,
                ..recipe_case("footprint-0377", FOOTPRINT_RIM_PITCH_ROW)
            },
        ];
        check_recipe::<Stadium>(
            &flat_cases,
            &[(12, 0), (14, 0)],
            CheckOpts {
                fit: Stadium::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn a_seat_block_fills_its_box_within_its_budget() {
        let cases = [
            recipe_case("seat-block-default", SEAT_BLOCK_ROW),
            recipe_case("seat-block-rust-south", SEAT_BLOCK_RUST_ROW),
        ];
        check_recipe::<Stadium>(
            &cases,
            &[(20, 0)],
            CheckOpts {
                fit: Stadium::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn a_seat_block_is_taller_at_its_back_than_at_its_front() {
        let size = [24.0, 4.5, 12.0];
        // No side named: the block fronts north (+z), so its back is at -z.
        let mesh = row_mesh::<Stadium>(SEAT_BLOCK_ROW, size, 0, 200);
        let corners = shares(&mesh, size, Side::N);
        let front = highest(&corners, |c| c[0] > 0.9);
        let back = highest(&corners, |c| c[0] < 0.1);
        assert!(front < 0.3, "front edge at {front}");
        assert!((back - 1.0).abs() < 1e-3, "back edge at {back}");
        assert!(back > front, "back {back} not above front {front}");
    }

    #[test]
    fn a_seat_block_draws_every_piece_at_its_whole_budget() {
        let size = [24.0, 4.5, 12.0];
        let params = plain(Kind::SeatBlock, Side::N);
        let at_budget = exact_mesh(&params, &site(size, 200));
        let huge = exact_mesh(&params, &site(size, 2000));
        assert_eq!(
            at_budget.triangles.len(),
            huge.triangles.len(),
            "a piece is missing at the row budget"
        );
        assert!(
            at_budget.triangles.len() <= 200,
            "{} triangles over the row budget",
            at_budget.triangles.len()
        );
    }

    /// A site of `size` with `budget` triangles and seed zero.
    fn site(size: [f32; 3], budget: u32) -> Site {
        Site {
            size,
            seed: 0,
            budget,
        }
    }

    /// The mesh of `params` built directly at `site`, unstretched.
    fn exact_mesh(params: &Params, site: &Site) -> OpenModelMesh {
        let mut m = Model::new();
        Stadium::build(params, site, &mut m);
        m.finish_with(site.size, FitMode::Exact)
    }

    /// Params of a kind fronting `front` with no features.
    fn plain(kind: Kind, front: Side) -> Params {
        Params {
            kind,
            style: Style::Blue,
            front: Some(front),
            features: Vec::new(),
        }
    }

    /// The share of `p` along `axis` in a box of `size` (x and z centred).
    fn fraction(p: [f32; 3], size: [f32; 3], axis: usize) -> f32 {
        (p[axis] + size[axis] / 2.0) / size[axis]
    }

    /// The fraction of `p` along the `front` direction in a box of `size`:
    /// 0 at the opposite edge, 1 at the front edge.
    fn front_fraction(p: [f32; 3], size: [f32; 3], front: Side) -> f32 {
        match front {
            Side::N => fraction(p, size, 2),
            Side::S => 1.0 - fraction(p, size, 2),
            Side::E => fraction(p, size, 0),
            Side::W => 1.0 - fraction(p, size, 0),
        }
    }

    /// Seat-colour corners of `mesh` whose height share is near `share` of `height`.
    fn seat_corners_at(mesh: &OpenModelMesh, height: f32, share: f32) -> Vec<[f32; 3]> {
        let mut out = Vec::new();
        for (index, (corners, _)) in mesh.triangles.iter().enumerate() {
            let Some(colours) = mesh.corner_colours.get(index) else {
                continue;
            };
            if !colours.contains(&SEAT_BLUE.0) {
                continue;
            }
            for p in corners {
                if (p[1] / height - share).abs() < 0.02 {
                    out.push(*p);
                }
            }
        }
        out
    }

    /// The pieces of a ground are placed edge to edge, so each row reaches its sides to 1 mm.
    #[test]
    fn the_stand_rows_reach_their_joins() {
        let rows: [(&str, [f32; 3]); 16] = [
            (
                r#"{ kind = "stand", style = "blue", front = "e" }"#,
                [15.98, 9.52, 64.0],
            ),
            (
                r#"{ kind = "stand", style = "blue", front = "e" }"#,
                [15.98, 9.52, 64.0],
            ),
            (
                r#"{ kind = "stand", style = "blue", front = "w" }"#,
                [15.98, 9.52, 64.0],
            ),
            (
                r#"{ kind = "stand", style = "blue", front = "w" }"#,
                [15.98, 9.52, 64.0],
            ),
            (
                r#"{ kind = "stand", style = "blue", front = "s" }"#,
                [64.0, 9.52, 16.0],
            ),
            (
                r#"{ kind = "stand", style = "blue", front = "s" }"#,
                [64.0, 9.52, 16.0],
            ),
            (
                r#"{ kind = "side_stand", style = "rust", front = "e", features = ["press_box", "doorway"] }"#,
                [48.0, 15.0, 81.24],
            ),
            (
                r#"{ kind = "side_stand", style = "rust", front = "w", features = ["press_box"] }"#,
                [48.0, 15.0, 81.24],
            ),
            (
                r#"{ kind = "end_stand", style = "rust", front = "s", features = ["low_back", "press_box", "masts", "doorway"] }"#,
                [128.0, 15.94, 26.85],
            ),
            (
                r#"{ kind = "end_stand", style = "rust", front = "n", features = ["doorway"] }"#,
                [128.0, 15.0, 39.06],
            ),
            (
                r#"{ kind = "side_stand", style = "rust", front = "e", features = ["doorway"] }"#,
                [48.0, 15.0, 80.0],
            ),
            (
                r#"{ kind = "side_stand", style = "rust", front = "w" }"#,
                [48.0, 15.0, 80.0],
            ),
            (
                r#"{ kind = "end_stand", style = "rust", front = "s", features = ["low_back", "press_box"] }"#,
                [128.0, 15.0, 26.85],
            ),
            (
                r#"{ kind = "end_stand", style = "rust", front = "s", features = ["low_back"] }"#,
                [128.0, 15.0, 26.85],
            ),
            (
                r#"{ kind = "end_stand", style = "rust", front = "n", features = ["doorway"] }"#,
                [128.0, 15.0, 39.06],
            ),
            (
                r#"{ kind = "end_stand", style = "rust", front = "n" }"#,
                [128.0, 15.0, 39.06],
            ),
        ];
        for (row, size) in rows {
            let case = recipe_case("join", row);
            let mesh = exact_mesh(&case.params, &site(size, 2000));
            for axis in [0, 2] {
                // Paint stands a hair off its face, and is not what the next piece meets.
                let solids = &mesh.triangles[..mesh.triangles.len() - mesh.decals];
                let along = solids.iter().flat_map(|(c, _)| c.iter().map(|p| p[axis]));
                let (lo, hi) =
                    along.fold((f32::MAX, f32::MIN), |(lo, hi), v| (lo.min(v), hi.max(v)));
                assert!(
                    (lo + size[axis] / 2.0).abs() < 1e-3 && (hi - size[axis] / 2.0).abs() < 1e-3,
                    "{row}: axis {axis} spans {lo}..{hi} of {}",
                    size[axis]
                );
            }
        }
    }

    #[test]
    fn a_stand_meets_its_ball_field() {
        let stand_size = [16.0, 9.5, 64.0];
        let field_size = [64.0, 9.5, 64.0];
        let stand_site = site(stand_size, 200);
        let stand_mesh = exact_mesh(&plain(Kind::Stand, Side::W), &stand_site);
        let stand_high = seat_corners_at(&stand_mesh, stand_size[1], 0.72);
        assert!(!stand_high.is_empty(), "stand has a high seat corner");
        for p in &stand_high {
            assert!(
                (p[1] / stand_size[1] - 0.72).abs() <= 0.02,
                "stand high seat corner {p:?} off 0.72 H"
            );
        }
        let field_site = site(field_size, 2000);
        let field_mesh = exact_mesh(&plain(Kind::Ballfield, Side::N), &field_site);
        let field_high = seat_corners_at(&field_mesh, field_size[1], 0.72);
        assert!(
            !field_high.is_empty(),
            "field has a high corner-seat corner"
        );
        for p in &field_high {
            assert!(
                (p[1] / field_size[1] - 0.72).abs() <= 0.02,
                "field high seat corner {p:?} off 0.72 H"
            );
        }
        // The field's low corner-seat edge points sit 0.25 along each edge from a corner.
        let field_low = seat_corners_at(&field_mesh, field_size[1], 0.06);
        assert!(!field_low.is_empty(), "field has low edge points");
        for p in &field_low {
            let fx = fraction(*p, field_size, 0);
            let fz = fraction(*p, field_size, 2);
            let on_edge = (fx < 0.02 && ((fz - 0.25).abs() < 0.02 || (fz - 0.75).abs() < 0.02))
                || (fx > 0.98 && ((fz - 0.25).abs() < 0.02 || (fz - 0.75).abs() < 0.02))
                || (fz < 0.02 && ((fx - 0.25).abs() < 0.02 || (fx - 0.75).abs() < 0.02))
                || (fz > 0.98 && ((fx - 0.25).abs() < 0.02 || (fx - 0.75).abs() < 0.02));
            assert!(on_edge, "field edge point {p:?} at fractions {fx}, {fz}");
        }
        // The stand's end inset e = 16 / 64 = 0.25 at its game size: its high back
        // seat corners sit a quarter of the long (z) side in from each end.
        let stand_back = seat_corners_at(&stand_mesh, stand_size[1], 0.72);
        assert!(!stand_back.is_empty(), "stand has high back corners");
        for p in &stand_back {
            let fz = fraction(*p, stand_size, 2);
            assert!(
                (fz - 0.25).abs() < 0.02 || (fz - 0.75).abs() < 0.02,
                "stand back corner {p:?} inset fraction {fz} is not 0.25"
            );
        }
    }

    #[test]
    fn a_light_tower_faces_its_lamps_front() {
        for front in [Side::N, Side::S, Side::E, Side::W] {
            let size = match front {
                Side::N | Side::S => [8.0, 20.0, 2.0],
                Side::E | Side::W => [2.0, 20.0, 8.0],
            };
            let mesh = exact_mesh(&plain(Kind::LightTower, front), &site(size, 560));
            assert_eq!(mesh.lamps.len(), 10, "{front:?}: two rows of five lamps");
            for &(p, _) in &mesh.lamps {
                let f = front_fraction(p, size, front);
                assert!(f > 0.8, "{front:?}: lamp front fraction {f}");
            }
        }
    }

    #[test]
    fn a_stand_faces_its_front() {
        for front in [Side::N, Side::S, Side::E, Side::W] {
            let size = match front {
                Side::N | Side::S => [64.0, 10.0, 16.0],
                Side::E | Side::W => [16.0, 10.0, 64.0],
            };
            let mesh = exact_mesh(&plain(Kind::Stand, front), &site(size, 200));
            let low = seat_corners_at(&mesh, size[1], 0.06);
            let high = seat_corners_at(&mesh, size[1], 0.72);
            assert!(
                !low.is_empty() && !high.is_empty(),
                "{front:?}: deck corners"
            );
            let low_front: Vec<f32> = low
                .iter()
                .map(|p| front_fraction(*p, size, front))
                .collect();
            let high_front: Vec<f32> = high
                .iter()
                .map(|p| front_fraction(*p, size, front))
                .collect();
            for f in &low_front {
                assert!(*f > 0.85, "{front:?}: low corner front fraction {f}");
            }
            for f in &high_front {
                assert!(*f < 0.15, "{front:?}: high corner front fraction {f}");
            }
            let mean = |xs: &[f32]| xs.iter().sum::<f32>() / xs.len() as f32;
            assert!(
                mean(&low_front) - mean(&high_front) >= 0.5,
                "{front:?}: low and high corners are not half the box apart"
            );
            let low_h = low.iter().map(|p| p[1]).fold(f32::MAX, f32::min);
            let high_h = high.iter().map(|p| p[1]).fold(f32::MIN, f32::max);
            assert!(
                high_h - low_h >= 0.5 * size[1],
                "{front:?}: deck rises {} of {}",
                high_h - low_h,
                size[1]
            );
        }
    }

    #[test]
    fn a_stands_back_wall_is_opposite_its_front_and_narrower_there() {
        for front in [Side::N, Side::S, Side::E, Side::W] {
            let size = match front {
                Side::N | Side::S => [64.0, 10.0, 16.0],
                Side::E | Side::W => [16.0, 10.0, 64.0],
            };
            let mesh = exact_mesh(&plain(Kind::Stand, front), &site(size, 200));
            // The tallest wall geometry is the back wall, on the side opposite `front`
            // (front fraction 0 there, 1 at the front edge).
            let mut wall_top = 0.0f32;
            let mut wall_corners: Vec<(f32, f32)> = Vec::new();
            for (index, (corners, _)) in mesh.triangles.iter().enumerate() {
                let Some(colours) = mesh.corner_colours.get(index) else {
                    continue;
                };
                if !colours.iter().all(|c| *c == WALL_STONE.0) {
                    continue;
                }
                for &p in corners {
                    let h = p[1] / size[1];
                    wall_top = wall_top.max(h);
                    wall_corners.push((front_fraction(p, size, front), h));
                }
            }
            assert!(!wall_corners.is_empty(), "{front:?}: no wall corners");
            assert!(
                (wall_top - 0.92).abs() < 0.01,
                "{front:?}: tallest wall at {wall_top}"
            );
            for &(f, h) in &wall_corners {
                if h > wall_top - 0.01 {
                    assert!(f < 0.15, "{front:?}: tallest wall front fraction {f}");
                }
            }
            // The plan is full width at the front and narrower at the back.
            let corners = shares(&mesh, size, front);
            let span = |keep: &dyn Fn(&[f32; 3]) -> bool| {
                let across: Vec<f32> = corners.iter().filter(|c| keep(c)).map(|c| c[1]).collect();
                across.iter().copied().fold(f32::MIN, f32::max)
                    - across.iter().copied().fold(f32::MAX, f32::min)
            };
            let front_span = span(&|c| c[0] > 0.9);
            let back_span = span(&|c| c[0] < 0.15);
            assert!(front_span > 0.99, "{front:?}: front width {front_span}");
            assert!(
                back_span < front_span,
                "{front:?}: back width {back_span} not narrower than front {front_span}"
            );
        }
    }

    #[test]
    fn no_bowl_is_an_octagon() {
        for budget in [820, 200] {
            let size = [64.0, 10.0, 64.0];
            let mesh = exact_mesh(&plain(Kind::Bowl, Side::S), &site(size, budget));
            let mut lo = [f32::INFINITY; 2];
            let mut hi = [f32::NEG_INFINITY; 2];
            let mut points = Vec::new();
            for (index, (corners, _)) in mesh.triangles.iter().enumerate() {
                let Some(colours) = mesh.corner_colours.get(index) else {
                    continue;
                };
                if !colours.contains(&SEAT_BLUE.0) {
                    continue;
                }
                for p in corners {
                    points.push([p[0], p[2]]);
                    lo[0] = lo[0].min(p[0]);
                    lo[1] = lo[1].min(p[2]);
                    hi[0] = hi[0].max(p[0]);
                    hi[1] = hi[1].max(p[2]);
                }
            }
            assert!(
                !points.is_empty(),
                "bowl has seat corners at budget {budget}"
            );
            let centre = [f32::midpoint(lo[0], hi[0]), f32::midpoint(lo[1], hi[1])];
            let mut angles = HashSet::new();
            for [x, z] in points {
                let angle = (z - centre[1]).atan2(x - centre[0]);
                angles.insert(((angle * 100.0).round() + 0.0).to_bits());
            }
            assert!(
                angles.len() >= 10,
                "budget {budget}: seat ring has {} corner angles",
                angles.len()
            );
            // The seat ring winds outward: its signed volume is positive.
            let mut volume = 0.0f32;
            for (index, (corners, _)) in mesh.triangles.iter().enumerate() {
                if mesh
                    .corner_colours
                    .get(index)
                    .is_some_and(|colours| colours.contains(&SEAT_BLUE.0))
                {
                    let [a, b, c] = *corners;
                    volume += dot(a, crate::solid::cross(b, c)) / 6.0;
                }
            }
            assert!(volume > 0.0, "budget {budget}: seat volume {volume}");
        }
    }

    #[test]
    fn a_gate_stands_on_its_front() {
        for front in [Side::N, Side::S, Side::E, Side::W] {
            let size = [64.0, 10.0, 64.0];
            let mut params = plain(Kind::Bowl, front);
            params.features = vec![Feature::Gate];
            let mesh = exact_mesh(&params, &site(size, 820));
            let mut gate_found = false;
            for (index, (corners, _)) in mesh.triangles.iter().enumerate() {
                let Some(colours) = mesh.corner_colours.get(index) else {
                    continue;
                };
                for p in corners {
                    let dist = 1.0 - front_fraction(*p, size, front);
                    if colours.contains(&CONCRETE_COOL.0) && dist <= 0.06 + 1e-4 {
                        gate_found = true;
                    }
                    assert!(
                        !(colours.contains(&SEAT_BLUE.0) && dist <= 0.06 + 1e-4),
                        "{front:?}: seat corner {p:?} within 0.06 of the front edge"
                    );
                }
            }
            assert!(
                gate_found,
                "{front:?}: no concrete gate corner at the front"
            );
        }
    }

    #[test]
    fn a_bowl_diamond_puts_home_plate_away_from_the_gate() {
        for front in [Side::N, Side::S, Side::E, Side::W] {
            let size = [64.0, 10.0, 64.0];
            let mut params = plain(Kind::Bowl, front);
            params.features = vec![Feature::Gate, Feature::Diamond];
            let mesh = exact_mesh(&params, &site(size, 820));
            // The dirt corner farthest from the box centre along `front` is the home corner.
            let home = mesh
                .triangles
                .iter()
                .enumerate()
                .filter(|(index, _)| {
                    mesh.corner_colours
                        .get(*index)
                        .is_some_and(|colours| colours.contains(&swatch::DIRT.0))
                })
                .flat_map(|(_, (corners, _))| corners.iter().copied())
                .map(|p| front_fraction(p, size, front))
                .max_by(|a, b| (a - 0.5).abs().total_cmp(&(b - 0.5).abs()));
            assert!(
                home.is_some_and(|share| share < 0.5),
                "{front:?}: the diamond's home corner lies at share {home:?} along the front"
            );
        }
    }

    #[test]
    fn features_are_refused_where_a_kind_does_not_draw_them() {
        for bad in [
            r#"{ kind = "ballfield", features = ["gate"] }"#,
            r#"{ kind = "ballfield", features = ["rim"] }"#,
            r#"{ kind = "stand", features = ["floodlights"] }"#,
            r#"{ kind = "stand", features = ["pitch"] }"#,
            r#"{ kind = "footprint", features = ["gate"] }"#,
            r#"{ kind = "footprint", features = ["floodlights"] }"#,
            r#"{ kind = "bowl", features = ["bare"] }"#,
            r#"{ kind = "bowl", features = ["pitch", "diamond"] }"#,
        ] {
            let value: toml::Value = toml::from_str::<toml::Value>(&format!("p = {bad}"))
                .expect("TOML row")
                .get("p")
                .cloned()
                .expect("row value");
            let err = check_row("stadium", value).expect_err(bad);
            assert!(err.to_string().contains("stadium"), "{bad}: {err}");
        }
        for good in [
            BALLFIELD_ROW,
            BOWL_ROW,
            STAND_ROW,
            r#"{ kind = "bowl", front = "e" }"#,
            r#"{ kind = "ballfield", features = ["floodlights"] }"#,
            r#"{ kind = "bowl", features = ["rim", "pitch"] }"#,
            r#"{ kind = "bowl", style = "rust" }"#,
            FOOTPRINT_BARE_ROW,
            FOOTPRINT_RIM_PITCH_ROW,
            r#"{ kind = "footprint", features = ["rim"] }"#,
        ] {
            let value: toml::Value = toml::from_str::<toml::Value>(&format!("p = {good}"))
                .expect("TOML row")
                .get("p")
                .cloned()
                .expect("row value");
            check_row("stadium", value).unwrap_or_else(|err| panic!("{good}: {err}"));
        }
    }
}
