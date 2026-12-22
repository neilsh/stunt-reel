//! The stadium recipe (#2346): a bowl, a ballfield, a stand, a flat footprint and a
//! floodlight tower (#2948).
//!
//! Each kind builds at yaw 0 in the box as given; `front` turns the kind's own plan
//! (`n` is `+z`, `s` `-z`, `e` `+x`, `w` `-x`). Shares are of the box: `x` across,
//! `z` along, `y` up. Paint is drawn as thin closed slabs just above its ground so
//! every solid stays closed and wound outward; the footprint is a flat [`Canvas`].

use core::f32::consts::{FRAC_1_SQRT_2, PI, TAU};

use serde::Deserialize;

use crate::parts::cable::strut;
use crate::parts::post::{post, post_row};
use crate::prelude::*;
use crate::solid::{BottomCap, Caps, Face, PrismSpec, SideShading, dot, facet, prism};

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

/// The palette index a floodlight lamp glows in.
const LAMP_INDEX: u8 = 218;

/// The paint roles one style gives a kind, taken from [`swatch`] plus the local [`SEAT_BLUE`], [`WALL_STONE`] and [`CONCRETE_COOL`].
#[derive(Clone, Copy, Debug)]
struct Roles {
    /// Seat banks, stand decks and corner seats.
    seat: Colour,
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
    const FIT: FitMode = FitMode::Stretch;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let Ok(bounds) = site.box3() else {
            return;
        };
        let mut budget = site.budget();
        let front = p.front.unwrap_or_default();
        let painted = roles(p.style);
        match p.kind {
            Kind::Bowl => bowl(p, bounds, front, painted, &mut budget, m),
            Kind::Ballfield => ballfield(p, bounds, front, painted, &mut budget, m),
            Kind::Stand => stand(bounds, front, painted, &mut budget, m),
            Kind::Footprint => footprint(p, bounds, painted, &mut budget, m),
            Kind::LightTower => light_tower(p, bounds, front, &mut budget, m),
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
            Kind::Stand => &[],
            Kind::LightTower => &[Feature::Supports],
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

/// Adds `child` to `m` when `budget` can pay for it.
fn add(m: &mut Model, budget: &mut Budget, child: Model) {
    m.try_add(budget, child);
}

/// One closed flat-shaded solid model of `solid` in `colour`.
fn solid_model(solid: Solid, colour: Colour) -> Model {
    let mut model = Model::new();
    model.add(solid, colour, Look::Flat);
    model
}

/// A closed flat-shaded box from metre corners `lo` to `hi`, or empty when invalid.
fn box_model(lo: [f32; 3], hi: [f32; 3], colour: Colour) -> Model {
    match Box3::try_new(lo, hi) {
        Ok(region) => solid_model(Solid::box_(region), colour),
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

/// A closed paint strip of share `width` along the segment `a` to `b` in share space.
#[expect(
    clippy::too_many_arguments,
    reason = "the strip's endpoints, width and height band are all caller-chosen"
)]
fn paint_strip(
    plan: Plan,
    a: [f32; 2],
    b: [f32; 2],
    width: f32,
    h0: f32,
    h1: f32,
    height: f32,
    colour: Colour,
) -> Model {
    let d = [b[0] - a[0], b[1] - a[1]];
    let len = (d[0] * d[0] + d[1] * d[1]).sqrt();
    if len.partial_cmp(&0.0) != Some(core::cmp::Ordering::Greater) {
        return Model::new();
    }
    let perp = [-d[1] / len * width / 2.0, d[0] / len * width / 2.0];
    let corners = [
        [a[0] - perp[0], a[1] - perp[1]],
        [a[0] + perp[0], a[1] + perp[1]],
        [b[0] + perp[0], b[1] + perp[1]],
        [b[0] - perp[0], b[1] - perp[1]],
    ];
    paint_slab(plan, &corners, h0, h1, height, colour)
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
    let a = plan.point(across.0, along.0, h.0, height);
    let b = plan.point(across.1, along.1, h.1, height);
    let lo = [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])];
    let hi = [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])];
    box_model(lo, hi, colour)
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
    let ellipse = Ellipse { centre, radii };
    let plan = Plan::of_ellipse(ellipse, front);
    let n = facets_for(budget.left());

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
    add(
        m,
        budget,
        solid_model(ring(ellipse, height, &seat_section, n), painted.seat),
    );
    if rim {
        let section = [(0.88, 0.0), (1.0, 0.0), (1.0, 1.0), (0.88, 1.0)];
        add(
            m,
            budget,
            solid_model(ring(ellipse, height, &section, n), painted.rim),
        );
    } else {
        let section = [(0.90, 0.0), (1.0, 0.0), (1.0, hs), (0.90, hs)];
        add(
            m,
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
    add(m, budget, solid_model(field, painted.field));

    // 4. The field paint, as thin closed slabs on the field top.
    bowl_paint(p, plan, painted, height, budget, m);

    // 5. The gate block on the front side, in the full box.
    if gate {
        let full = Plan::of_box(bounds, front);
        add(
            m,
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
    add(
        m,
        budget,
        bowl_aisles(ellipse, slope, n, height, painted.concrete),
    );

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
            child.push(box_model(
                [base[0] - hw, 0.85 * height, base[2] - hl],
                [base[0] + hw, height, base[2] + hl],
                CONCRETE_COOL,
            ));
            child.lamp([base[0], 0.93 * height, base[2]], LAMP_INDEX);
        }
        add(m, budget, child);
    }
}

/// Paints the bowl's field (piece 4): a pitch or a diamond, in thin closed slabs.
fn bowl_paint(
    p: &Params,
    plan: Plan,
    painted: Roles,
    height: f32,
    budget: &mut Budget,
    m: &mut Model,
) {
    let base = 0.0205;
    let top = 0.0235;
    if has(&p.features, Feature::Pitch) {
        let (floor, pitch) = if p.style == Style::Rust {
            (
                paint_slab(
                    plan,
                    &[[0.30, 0.24], [0.70, 0.24], [0.70, 0.76], [0.30, 0.76]],
                    base,
                    top,
                    height,
                    painted.dirt,
                ),
                paint_slab(
                    plan,
                    &[[0.36, 0.30], [0.64, 0.30], [0.64, 0.70], [0.36, 0.70]],
                    top,
                    top + 0.003,
                    height,
                    painted.field,
                ),
            )
        } else {
            (
                paint_slab(
                    plan,
                    &[[0.36, 0.30], [0.64, 0.30], [0.64, 0.70], [0.36, 0.70]],
                    base,
                    top,
                    height,
                    painted.dirt,
                ),
                paint_slab(
                    plan,
                    &[
                        [0.385, 0.325],
                        [0.615, 0.325],
                        [0.615, 0.675],
                        [0.385, 0.675],
                    ],
                    top,
                    top + 0.003,
                    height,
                    painted.field,
                ),
            )
        };
        add(m, budget, floor);
        add(m, budget, pitch);
        let rect: [[f32; 2]; 4] = if p.style == Style::Rust {
            [[0.36, 0.30], [0.64, 0.30], [0.64, 0.70], [0.36, 0.70]]
        } else {
            [
                [0.385, 0.325],
                [0.615, 0.325],
                [0.615, 0.675],
                [0.385, 0.675],
            ]
        };
        outline(plan, rect, top + 0.003, height, painted.line, budget, m);
    } else if has(&p.features, Feature::Diamond) {
        let half = 0.22 * FRAC_1_SQRT_2;
        // Home plate sits at the back, away from the gate on the `front` side.
        let home = [0.5, 0.22];
        let centre = [0.5, 0.22 + half];
        let outer = diamond_corners(home, centre, half);
        add(
            m,
            budget,
            paint_slab(plan, &outer, base, top, height, painted.dirt),
        );
        let inner = diamond_corners([0.5, centre[1] - half * 0.68], centre, half * 0.68);
        add(
            m,
            budget,
            paint_slab(plan, &inner, top, top + 0.003, height, painted.field),
        );
        for side in [outer[1], outer[3]] {
            let end = [
                home[0] + (side[0] - home[0]) * 2.0,
                home[1] + (side[1] - home[1]) * 2.0,
            ];
            add(
                m,
                budget,
                paint_strip(
                    plan,
                    home,
                    end,
                    0.008,
                    top + 0.003,
                    top + 0.006,
                    height,
                    painted.line,
                ),
            );
        }
    }
}

/// Paints white strips along the four edges of the share-space rectangle `rect`.
fn outline(
    plan: Plan,
    rect: [[f32; 2]; 4],
    h: f32,
    height: f32,
    colour: Colour,
    budget: &mut Budget,
    m: &mut Model,
) {
    let [r0, r1, r2, r3] = rect;
    for (a, b) in [(r0, r1), (r1, r2), (r2, r3), (r3, r0)] {
        add(
            m,
            budget,
            paint_strip(plan, a, b, 0.008, h, h + 0.003, height, colour),
        );
    }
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
        add(
            m,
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
        add(m, budget, strut(bar_a, bar_b, half_post, painted.goal));
    }
}

/// Thin aisle strips up the seat slope, one per two facets, standing proud of the
/// slope between `(r_in, h_in)` and `(r_out, h_out)`.
fn bowl_aisles(
    ellipse: Ellipse,
    slope: ((f32, f32), (f32, f32)),
    n: usize,
    height: f32,
    colour: Colour,
) -> Model {
    let ((r_in, h_in), (r_out, h_out)) = slope;
    let slope_h = |r: f32| {
        let t = if (r_out - r_in).abs() > f32::EPSILON {
            ((r - r_in) / (r_out - r_in)).clamp(0.0, 1.0)
        } else {
            0.0
        };
        h_in + (h_out - h_in) * t
    };
    let point = |r: f32, angle: f32, h: f32| {
        let (sin, cos) = angle.sin_cos();
        [
            ellipse.centre[0] + r * ellipse.radii[0] * cos,
            h * height,
            ellipse.centre[1] + r * ellipse.radii[1] * sin,
        ]
    };
    let r_mid = f32::midpoint(r_in, r_out);
    let delta = 0.006 / r_mid.max(0.01);
    let mut child = Model::new();
    let mut k = 0;
    while k < n {
        let angle = TAU * k as f32 / n as f32;
        let top = [
            point(r_in + 0.01, angle - delta, slope_h(r_in + 0.01) + 0.005),
            point(r_out - 0.01, angle - delta, slope_h(r_out - 0.01) + 0.005),
            point(r_out - 0.01, angle + delta, slope_h(r_out - 0.01) + 0.005),
            point(r_in + 0.01, angle + delta, slope_h(r_in + 0.01) + 0.005),
        ];
        let bottom = top.map(|p| [p[0], (p[1] / height - 0.013) * height, p[2]]);
        child.add(hexa(top, bottom), colour, Look::Flat);
        k += 2;
    }
    child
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
    add(m, budget, solid_model(pole, CONCRETE_COOL));
    // The footing spans the box's depth.
    add(
        m,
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
            add(
                m,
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
        add(
            m,
            budget,
            plan_box(
                plan,
                (0.0, 1.0),
                (0.42, 0.58),
                (low, low + 0.098),
                height,
                steel,
            ),
        );
        for k in 0..5 {
            let left = 0.012 + 0.2 * k as f32;
            let mut head = plan_box(
                plan,
                (left, left + 0.176),
                (0.58, 0.82),
                (low + 0.012, low + 0.086),
                height,
                swatch::WHITE,
            );
            head.lamp(
                plan.point(left + 0.088, 0.86, low + 0.049, height),
                LAMP_INDEX,
            );
            add(m, budget, head);
        }
    }
}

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
    add(
        m,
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

    // 2. The field paint: track ring, infield, mound and foul lines.
    let track = [(0.84, 0.0105), (0.94, 0.0105), (0.94, 0.014), (0.84, 0.014)];
    add(
        m,
        budget,
        solid_model(ring(ellipse, height, &track, 12), painted.dirt),
    );
    let half = 0.26 * FRAC_1_SQRT_2;
    let home = [0.5, 0.90];
    let centre = [0.5, 0.90 - half];
    let outer = diamond_corners(home, centre, half);
    add(
        m,
        budget,
        paint_slab(plan, &outer, 0.0105, 0.014, height, painted.dirt),
    );
    let inner = diamond_corners([0.5, centre[1] + half * 0.68], centre, half * 0.68);
    add(
        m,
        budget,
        paint_slab(plan, &inner, 0.0145, 0.0175, height, painted.field),
    );
    let mound_centre = plan.xz(centre[0], centre[1]);
    let mound = prism(PrismSpec {
        sides: 10,
        top_radius: 1.0,
        phase_radians: 0.0,
        side_shading: SideShading::Faceted,
        bottom_cap: BottomCap::Capped,
    })
    .fit(
        [
            mound_centre[0] - 0.03 * ellipse.radii[0],
            0.0175 * height,
            mound_centre[1] - 0.03 * ellipse.radii[1],
        ],
        [
            mound_centre[0] + 0.03 * ellipse.radii[0],
            0.0205 * height,
            mound_centre[1] + 0.03 * ellipse.radii[1],
        ],
    );
    add(m, budget, solid_model(mound, painted.dirt));
    for side in [outer[1], outer[3]] {
        let end = [
            home[0] + (side[0] - home[0]) * 2.2,
            home[1] + (side[1] - home[1]) * 2.2,
        ];
        add(
            m,
            budget,
            paint_strip(plan, home, end, 0.01, 0.0145, 0.0175, height, painted.line),
        );
    }

    // 3. Corner seats: closed triangular wedges at the four corners.
    let corners: [[f32; 2]; 4] = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
    for corner in corners {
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
        add(m, budget, solid_model(wedge(bottom, top), painted.seat));
    }

    // 4. One thin aisle strip down each corner seat face.
    let mut aisles = Model::new();
    for corner in corners {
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
        let strip =
            |q: [f32; 2], sign: f32| [q[0] + sign * perp[0] * 0.006, q[1] + sign * perp[1] * 0.006];
        let a = strip(start, -1.0);
        let b = strip(start, 1.0);
        let c = strip(mid, 1.0);
        let d = strip(mid, -1.0);
        let top = [
            plan.point(a[0], a[1], seat_h(a) + 0.004, height),
            plan.point(b[0], b[1], seat_h(b) + 0.004, height),
            plan.point(c[0], c[1], seat_h(c) + 0.004, height),
            plan.point(d[0], d[1], seat_h(d) + 0.004, height),
        ];
        let bottom = top.map(|pt| [pt[0], pt[1] - 0.008 * height, pt[2]]);
        aisles.add(hexa(top, bottom), painted.concrete, Look::Flat);
    }
    add(m, budget, aisles);

    // 5. The outfield fence ring, passing under the corner seats.
    let fence = [(0.94, 0.0), (0.95, 0.0), (0.95, 0.10), (0.94, 0.10)];
    let n = facets_for(budget.left());
    add(
        m,
        budget,
        solid_model(ring(ellipse, height, &fence, n), painted.wall),
    );

    // 6. Dugouts either side of the home corner, set into the track.
    for across in [0.34, 0.66] {
        add(
            m,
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

    // 7. Corner masts, always drawn: the piece reaching h 1.0.
    let inset = 0.015;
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
    add(m, budget, masts);

    // 8. Floodlight heads and lamps on the corner masts.
    if has(&p.features, Feature::Floodlights) {
        let mut heads = Model::new();
        for &[x, z] in &mast_points {
            heads.push(box_model(
                [x - 0.02 * w, 0.86 * height, z - 0.02 * l],
                [x + 0.02 * w, 0.99 * height, z + 0.02 * l],
                CONCRETE_COOL,
            ));
            heads.lamp([x, 0.93 * height, z], LAMP_INDEX);
        }
        add(m, budget, heads);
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
    0.06 + ((c - 0.02) / 0.88).clamp(0.0, 1.0) * 0.66
}

/// Builds the stand into `m`, spending from `budget` in piece order. `a` runs along
/// the box's long side and `c` from the `front` (field) side to the back.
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

    // 1. The seat deck.
    let deck_top = [
        point(e, 0.02, 0.06),
        point(1.0 - e, 0.02, 0.06),
        point(1.0, 0.90, 0.72),
        point(0.0, 0.90, 0.72),
    ];
    let deck_bottom = deck_top.map(|p| [p[0], 0.001 * height, p[2]]);
    add(
        m,
        budget,
        solid_model(hexa(deck_top, deck_bottom), painted.seat),
    );

    // 2. The back wall, up to the canopy.
    let bw_a = point(0.0, 0.90, 0.0);
    let bw_b = point(1.0, 1.0, 0.92);
    add(
        m,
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
        let corners: [[f32; 2]; 4] = if left {
            [[e, 0.02], [0.0, 0.90], [0.015, 0.90], [e + 0.015, 0.02]]
        } else {
            [
                [1.0 - e, 0.02],
                [1.0, 0.90],
                [0.985, 0.90],
                [1.0 - e - 0.015, 0.02],
            ]
        };
        let top: [[f32; 3]; 4] = corners.map(|[a, c]| point(a, c, deck_h(c) + 0.04));
        let bottom = top.map(|p| [p[0], 0.0, p[2]]);
        add(m, budget, solid_model(hexa(top, bottom), painted.wall));
    }

    // 4. The canopy slab; its top at the front reaches h 1.0.
    let canopy_top = [
        point(0.04, 0.50, 1.0),
        point(0.96, 0.50, 1.0),
        point(0.96, 1.0, 0.96),
        point(0.04, 1.0, 0.96),
    ];
    let canopy_under = [
        point(0.04, 0.50, 0.96),
        point(0.96, 0.50, 0.96),
        point(0.96, 1.0, 0.92),
        point(0.04, 1.0, 0.92),
    ];
    add(
        m,
        budget,
        solid_model(hexa(canopy_top, canopy_under), painted.concrete),
    );

    // 5. Canopy posts from the deck to the canopy underside.
    let mut posts = Model::new();
    for a in [0.2, 0.5, 0.8] {
        let deck = deck_h(0.52);
        let under = 0.96 - ((0.52 - 0.50) / 0.50) * 0.04;
        posts.push(post(
            point(a, 0.52, deck),
            (under - deck) * height,
            0.004 * a_span,
            painted.concrete,
        ));
    }
    add(m, budget, posts);

    // 6. Three aisle strips down the deck.
    let mut aisles = Model::new();
    for a in [0.35, 0.5, 0.65] {
        let hw = 0.0075;
        let top = [
            point(a - hw, 0.02, deck_h(0.02) + 0.005),
            point(a + hw, 0.02, deck_h(0.02) + 0.005),
            point(a + hw, 0.90, deck_h(0.90) + 0.005),
            point(a - hw, 0.90, deck_h(0.90) + 0.005),
        ];
        let bottom = [
            point(a - hw, 0.02, deck_h(0.02) - 0.01),
            point(a + hw, 0.02, deck_h(0.02) - 0.01),
            point(a + hw, 0.90, deck_h(0.90) - 0.01),
            point(a - hw, 0.90, deck_h(0.90) - 0.01),
        ];
        aisles.add(hexa(top, bottom), painted.concrete, Look::Flat);
    }
    add(m, budget, aisles);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{CheckOpts, RecipeCase, check_recipe, recipe_case};
    use std::collections::HashSet;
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
            recipe_case("light-tower-0650", LIGHT_TOWER_ROW),
            recipe_case("light-tower-064E", LIGHT_TOWER_SUPPORTS_ROW),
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
                (56, 1),
                (56, 2),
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
        // The stand's end inset e = 16 / 64 = 0.25 at its game size: its low front
        // seat corners sit a quarter of the long (z) side in from each end.
        let stand_low = seat_corners_at(&stand_mesh, stand_size[1], 0.06);
        assert!(!stand_low.is_empty(), "stand has low front corners");
        for p in &stand_low {
            let fz = fraction(*p, stand_size, 2);
            assert!(
                (fz - 0.25).abs() < 0.02 || (fz - 0.75).abs() < 0.02,
                "stand front corner {p:?} inset fraction {fz} is not 0.25"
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
