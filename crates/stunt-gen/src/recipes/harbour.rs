//! Harbour props (#2358).
//!
//! A rubble breakwater beside a quay and basin, drawn with less detail on a smaller budget, a
//! flat timber jetty tile on water, a portal crane (#3068), and concrete piers on timber piles:
//! a length, the landing and the far pier with its lighthouse (#3198).

use serde::Deserialize;

use crate::colour::LIGHTHOUSE_SHAFT_GLOW;
use crate::parts::cable::strut;
use crate::parts::mark::{On, mark, rect};
use crate::parts::post::post;
use crate::parts::truss::{self, Pattern};
use crate::prelude::*;
use crate::solid::{Caps, Round, SideShading, dot, facet, rod, taper_sides};
use stunt_core::contracts::EmissiveMaterial;

/// The harbour recipe.
#[derive(Clone, Copy, Debug)]
pub struct Harbour;

/// Which harbour a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A low faceted rubble breakwater beside a quay, with jetties and a harbour light.
    Breakwater,
    /// A flat water tile with a timber jetty and head.
    JettyTile,
    /// A fixed portal crane: splayed legs, a glazed house and a lattice jib toward `+z`.
    PortalCrane,
    /// A length of concrete pier on timber piles, railed on `-x` and stepping one metre toward
    /// `+x` for every two toward `+z`, so that lengths laid end to end meet.
    Pier,
    /// A pier's landward end: half its length is a bent pier, half a gangway down to the shore.
    PierLanding,
    /// A whole pier seen from afar, with a rock and a lighthouse at its `+z` head.
    PierLight,
}

/// What a harbour row says.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which harbour it is.
    pub kind: Kind,
    /// A `pier` with mooring bollards along its open side, one every 8 m.
    #[serde(default)]
    pub bollards: bool,
}

// Harbour greys, in place of `swatch::GREY`, `swatch::NAVY_GREY` and darkened or lightened
// `swatch::ROCK`.

/// The quay.
const QUAY_STONE: Colour = Colour::hex(0x93_9d_b1);

/// The quay's bollards.
const BOLLARD: Colour = Colour::hex(0x4a_54_62);

/// The darker rock facets.
const ROCK_SHADE: Colour = Colour::hex(0x82_8b_a1);

/// The darkest rock facets and the boulders' shaded sides.
const ROCK_DARK: Colour = Colour::hex(0x76_7e_95);

/// The lighter rock facets.
const ROCK_LIGHT: Colour = Colour::hex(0xa6_b0_c5);

/// A share of a box that parts faces of two colours off one plane.
const HAIR: f32 = 0.000_05;

impl Recipe for Harbour {
    const NAME: &'static str = "harbour";
    const FLOOR: u32 = 108;
    const FIT: FitMode = FitMode::Exact;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let Ok(bounds) = site.box3() else {
            return;
        };
        let mut budget = site.budget();
        match p.kind {
            Kind::Breakwater => breakwater(bounds, &mut budget, m),
            Kind::JettyTile => jetty_tile(bounds, &mut budget, m),
            Kind::PortalCrane => portal_crane(bounds, &mut budget, m),
            Kind::Pier => pier(bounds, p.bollards, &mut budget, m),
            Kind::PierLanding => pier_landing(bounds, &mut budget, m),
            Kind::PierLight => pier_light(bounds, &mut budget, m),
        }
        m.ground(GroundKind::Water, |c| c == swatch::WATER.0);
    }

    fn check(p: &Params) -> Result<(), RecipeError> {
        if p.bollards && p.kind != Kind::Pier {
            return Err(RecipeError::invalid(
                "bollards belong to the pier kind".to_owned(),
            ));
        }
        Ok(())
    }
}

/// The authored `(u, v)` share of `b` as a mesh `[x, z]` point.
///
/// Authored `u` runs from the image left to right while the mesh's `+x` sits at the image
/// left, so `x` is mirrored; `v` runs from the box's near edge to its far edge.
fn pt(b: Box3, u: f32, v: f32) -> [f32; 2] {
    let size = b.size();
    [b.max()[0] - u * size[0], b.min()[2] + v * size[2]]
}

/// Adds one closed box spanning authored `[u, y, v]` shares `lo..hi` to `m`.
///
/// The box grows by a hair (`OVERLAP`) on every side share so neighbours overlap instead of
/// sharing an edge: two boxes face to face along one plane would repeat the same directed
/// edge, and the combined mesh would not read as closed solids.
/// The hair never passes a side of `b` or its floor.
fn add_box(
    m: &mut Model,
    budget: &mut Budget,
    b: Box3,
    lo: [f32; 3],
    hi: [f32; 3],
    colour: Colour,
) {
    const OVERLAP: f32 = 0.001;
    let lo = lo.map(|s| (s - OVERLAP).max(0.0));
    let hi = hi.map(|s| (s + OVERLAP).min(1.0));
    let [x0, z0] = pt(b, lo[0], lo[2]);
    let [x1, z1] = pt(b, hi[0], hi[2]);
    let y_lo = b.min()[1] + lo[1] * b.height();
    let y_hi = b.min()[1] + hi[1] * b.height();
    let Ok(inner) = Box3::from_min_max(
        [x0.min(x1), y_lo.min(y_hi), z0.min(z1)],
        [x0.max(x1), y_lo.max(y_hi), z0.max(z1)],
    ) else {
        return;
    };
    m.try_add_solid(budget, Solid::box_(inner), colour, Look::Flat);
}

/// The six tapered sides of a rubble mound from authored `a` to `end`, each placed and coloured.
///
/// `half_width` is a share of the box's shorter horizontal side and `height` a share of its
/// height. The side order is `-x, +x, -z, +z, top, floor` (see [`taper_sides`]).
fn mound_sides(
    b: Box3,
    a: [f32; 2],
    end: [f32; 2],
    half_width: f32,
    height: f32,
) -> Vec<(Solid, Colour)> {
    let [ax, az] = pt(b, a[0], a[1]);
    let [bx, bz] = pt(b, end[0], end[1]);
    let (dx, dz) = (bx - ax, bz - az);
    let length = dx.hypot(dz);
    let size = b.size();
    let half_width_m = half_width * size[0].min(size[2]);
    let height_m = height * b.height();
    let colours = [
        swatch::ROCK,
        swatch::ROCK,
        ROCK_DARK,
        ROCK_DARK,
        swatch::OLIVE_DRAB,
        swatch::ROCK.darker(0.35),
    ];
    let yaw = dx.atan2(dz).to_degrees();
    taper_sides([0.325, 0.325, 0.15, 0.15], true)
        .into_iter()
        .zip(colours)
        .filter(|(side, _)| side.tris() > 0)
        .map(|(side, colour)| {
            (
                side.translate([-0.5, 0.0, 0.0])
                    .scale([2.0 * half_width_m, height_m, length])
                    .yaw_deg(yaw)
                    .translate([ax, 0.0, az]),
                colour,
            )
        })
        .collect()
}

/// Adds one rubble mound from authored `a` to `end` to `m`.
fn add_mound(
    m: &mut Model,
    budget: &mut Budget,
    b: Box3,
    a: [f32; 2],
    end: [f32; 2],
    half_width: f32,
    height: f32,
) {
    let mut child = Model::new();
    for (solid, colour) in mound_sides(b, a, end, half_width, height) {
        child.add(solid, colour, Look::Flat);
    }
    m.try_add(budget, child);
}

/// The breakwater arm's stations from the basin to its tip: authored `(u, v)`, half width as a
/// share of the box's shorter side, height as a share of the box's height, and how far the crest
/// sits off the centre line as a share of the half width.
const ARM: [([f32; 2], f32, f32, f32); 5] = [
    ([0.397, 0.504], 0.125, 0.307, 0.20),
    ([0.377, 0.644], 0.085, 0.452, -0.30),
    ([0.418, 0.765], 0.095, 0.275, 0.25),
    ([0.377, 0.886], 0.055, 0.388, -0.15),
    ([0.392, 0.996], 0.030, 0.162, 0.0),
];

/// The rubble heap across the basin's mouth, in [`ARM`]'s terms.
const HEAP: [([f32; 2], f32, f32, f32); 3] = [
    ([0.692, 0.313], 0.045, 0.179, 0.0),
    ([0.835, 0.192], 0.135, 0.387, -0.25),
    ([0.967, 0.061], 0.045, 0.211, 0.2),
];

/// The share of its height at which a rubble ridge's facets are judged flat enough for moss.
const MOSS_SLOPE: f32 = 0.622;

/// One faceted rubble ridge lofted through `stations`, each facet its own shade of rock and a
/// few upper ones mossed.
fn add_ridge<const N: usize>(
    m: &mut Model,
    budget: &mut Budget,
    b: Box3,
    stations: &[([f32; 2], f32, f32, f32); N],
) {
    let size = b.size();
    let scale = size[0].min(size[2]);
    let centres = stations.map(|(at, ..)| pt(b, at[0], at[1]));
    let rings: Vec<Vec<[f32; 3]>> = stations
        .iter()
        .zip(centres)
        .enumerate()
        .map(|(k, (&(_, half_width, height, crest), [x, z]))| {
            let at = |i: usize| centres.get(i).copied().unwrap_or([x, z]);
            let [px, pz] = at(k.saturating_sub(1));
            let [nx, nz] = at(k + 1);
            let length = (nx - px).hypot(nz - pz);
            let across = [(nz - pz) / length, (px - nx) / length];
            let w = half_width * scale;
            let h = height * b.height();
            [
                (-1.0, 0.0),
                (-0.65, 0.6),
                (crest, 1.0),
                (0.6, 0.5),
                (1.0, 0.0),
            ]
            .map(|(s, t)| [x + across[0] * s * w, t * h, z + across[1] * s * w])
            .to_vec()
        })
        .collect();
    let Ok(ridge) = Solid::loft(&rings, Caps::Both, SideShading::Faceted) else {
        return;
    };
    let shades = [swatch::ROCK, ROCK_SHADE, ROCK_LIGHT, ROCK_DARK];
    let mut child = Model::new();
    for (index, &face) in ridge.faces.iter().enumerate() {
        // Moss goes by the slope of a ridge `MOSS_SLOPE` as tall, so that a facet's colour
        // does not turn on how high the box makes the rubble.
        let [x, y, z] = facet(ridge.corners(face));
        let normal = [x, y / MOSS_SLOPE, z];
        let up = normal[1] / dot(normal, normal).sqrt().max(f32::EPSILON);
        let colour = if up > 0.5 && (index * 7) % 11 < 2 {
            swatch::OLIVE_DRAB
        } else {
            shades
                .iter()
                .copied()
                .cycle()
                .nth(index)
                .unwrap_or(swatch::ROCK)
        };
        let solid = Solid {
            verts: ridge.verts.clone(),
            faces: vec![face],
        };
        child.add(solid, colour, Look::Flat);
    }
    m.try_add(budget, child);
}

/// The rubble breakwater: basin, quay, rubble and harbour light, then jetties, bollards and
/// boulders while the budget lasts, so a far stand-in's smaller budget sheds the last of them.
fn breakwater(b: Box3, budget: &mut Budget, m: &mut Model) {
    add_box(
        m,
        budget,
        b,
        [0.286, 0.0, HAIR + 0.001],
        [0.794, 0.066, 0.524 - HAIR],
        swatch::WATER,
    );
    add_box(
        m,
        budget,
        b,
        [0.0, 0.0, 0.0],
        [0.286, 0.42, 0.524],
        QUAY_STONE,
    );
    add_ridge(m, budget, b, &ARM);
    add_ridge(m, budget, b, &HEAP);
    // The light's top is the box's top; the rubble stays under half of it.
    add_box(
        m,
        budget,
        b,
        [0.392, 0.0, 0.951],
        [0.423, 0.999, 0.981],
        swatch::RED,
    );
    let details: [([f32; 3], [f32; 3], Colour); 7] = [
        ([0.286, 0.323, 0.142], [0.448, 0.371, 0.192], swatch::WOOD),
        (
            [0.423, 0.066, 0.152],
            [0.443, 0.323, 0.182],
            swatch::DARK_WOOD,
        ),
        ([0.286, 0.323, 0.333], [0.448, 0.371, 0.383], swatch::WOOD),
        (
            [0.423, 0.066, 0.343],
            [0.443, 0.323, 0.373],
            swatch::DARK_WOOD,
        ),
        ([0.245, 0.42, 0.046], [0.275, 0.516, 0.076], BOLLARD),
        ([0.245, 0.42, 0.247], [0.275, 0.516, 0.277], BOLLARD),
        ([0.245, 0.42, 0.448], [0.275, 0.516, 0.479], BOLLARD),
    ];
    for (lo, hi, colour) in details {
        add_box(m, budget, b, lo, hi, colour);
    }
    let boulders: [([f32; 2], [f32; 2], f32, f32); 4] = [
        ([0.296, 0.604], [0.326, 0.644], 0.035, 0.195),
        ([0.286, 0.775], [0.326, 0.815], 0.04, 0.227),
        ([0.468, 0.835], [0.489, 0.886], 0.03, 0.178),
        ([0.672, 0.242], [0.712, 0.202], 0.035, 0.178),
    ];
    for (a, end, half_width, height) in boulders {
        add_mound(m, budget, b, a, end, half_width, height);
    }
}

/// A closed loft through rectangles `[x0, x1, y, z0, z1]` in shares of `b`.
fn block(b: Box3, rings: &[[f32; 5]], colour: Colour) -> Model {
    let rings: Vec<Vec<[f32; 3]>> = rings
        .iter()
        .map(|&[x0, x1, y, z0, z1]| {
            [[x0, z0], [x1, z0], [x1, z1], [x0, z1]]
                .map(|[x, z]| b.point_at([x, y, z]))
                .to_vec()
        })
        .collect();
    let mut model = Model::new();
    if let Ok(solid) = Solid::loft(&rings, Caps::Both, SideShading::Faceted) {
        model.add(solid, colour, Look::Flat);
    }
    model
}

/// Closed rods between share points of `b`, `radius` metres thick.
fn members(b: Box3, ends: &[([f32; 3], [f32; 3])], radius: f32, colour: Colour) -> Model {
    let mut model = Model::new();
    for &(from, to) in ends {
        let solid = rod(b.point_at(from), b.point_at(to), radius, 6);
        if solid.tris() > 0 {
            model.add(solid, colour, Look::Flat);
        }
    }
    model
}

/// The crane's brick-red house under a grey roof, on a railed gallery, with a counterweight
/// at the back.
fn machinery_house(b: Box3, budget: &mut Budget, m: &mut Model) {
    let slab = |[x0, x1]: [f32; 2], [y0, y1]: [f32; 2], [z0, z1]: [f32; 2], colour| {
        block(b, &[[x0, x1, y0, z0, z1], [x0, x1, y1, z0, z1]], colour)
    };
    let gallery = slab(
        [0.0, 1.0],
        [0.375, 0.395],
        [0.04, 0.37],
        swatch::GREY.darker(0.3),
    );
    m.try_add(budget, gallery);
    let mut walls = slab([0.1, 0.9], [0.394, 0.55], [0.07, 0.34], swatch::BRICK);
    // A pale stripe painted round the house.
    for (on, along) in [
        (On::Left(0.1), [0.07, 0.34]),
        (On::Right(0.9), [0.07, 0.34]),
        (On::Back(0.07), [0.1, 0.9]),
        (On::Front(0.34), [0.1, 0.9]),
    ] {
        let stripe = rect(along, [0.485, 0.515]);
        mark(b, on, 0.001, &stripe, swatch::WALL).lay(&mut walls, &mut Budget(u32::MAX));
    }
    m.try_add(budget, walls);
    m.try_add(
        budget,
        block(
            b,
            &[
                [0.06, 0.94, 0.549, 0.06, 0.35],
                [0.42, 0.58, 0.66, 0.09, 0.32],
            ],
            swatch::NAVY_GREY,
        ),
    );
    let weight = slab([0.22, 0.78], [0.40, 0.52], [0.0, 0.075], swatch::BLACK);
    m.try_add(budget, weight);
    let rails: Vec<([f32; 3], [f32; 3])> = [0.02, 0.98]
        .into_iter()
        .flat_map(|x| {
            let post = |z: f32| ([x, 0.39, z], [x, 0.45, z]);
            [
                post(0.05),
                post(0.205),
                post(0.36),
                ([x, 0.45, 0.045], [x, 0.45, 0.365]),
            ]
        })
        .collect();
    m.try_add(budget, members(b, &rails, 0.008 * b.width(), swatch::GOLD));
}

/// The portal crane: four legs, a peaked house with a cab to starboard (`-x`) and a lattice
/// jib rising toward `+z`.
fn portal_crane(b: Box3, budget: &mut Budget, m: &mut Model) {
    let grey = swatch::GREY;
    let mut legs = Model::new();
    for [x0, x1] in [[0.02, 0.24], [0.76, 0.98]] {
        let inner = if x0 < 0.5 { 0.05 } else { -0.05 };
        let (lo, hi) = (x0 + 0.06, x1 - 0.06);
        for ([z0, z1], head) in [([HAIR, 0.05], 0.10), ([0.32, 0.37], 0.27)] {
            legs.push(block(
                b,
                &[[lo, hi, 0.0, z0, z1], [lo, hi, 0.17, z0, z1]],
                grey.darker(0.3),
            ));
            legs.push(block(
                b,
                &[
                    [lo, hi, 0.169, z0, z1],
                    [lo + inner, hi + inner, 0.39, head - 0.025, head + 0.025],
                ],
                grey,
            ));
        }
    }
    m.try_add(budget, legs);
    // A rail bogie under each foot.
    let mut bogies = Model::new();
    for x in [[0.03, 0.23], [0.77, 0.97]] {
        for z in [[0.0, 0.075], [0.295, 0.395]] {
            bogies.push(block(
                b,
                &[
                    [x[0], x[1], 0.0, z[0], z[1]],
                    [x[0], x[1], 0.04, z[0], z[1]],
                ],
                swatch::GOLD,
            ));
        }
    }
    m.try_add(budget, bogies);
    let mut beams = Model::new();
    for [z0, z1] in [[0.08, 0.12], [0.25, 0.29]] {
        beams.push(block(
            b,
            &[[0.08, 0.92, 0.33, z0, z1], [0.08, 0.92, 0.385, z0, z1]],
            grey,
        ));
    }
    m.try_add(budget, beams);
    machinery_house(b, budget, m);
    // The glazed cab juts from the starboard front corner.
    let mut cab = block(
        b,
        &[[0.0, 0.26, 0.45, 0.30, 0.40], [0.0, 0.26, 0.64, 0.30, 0.37]],
        swatch::WALL,
    );
    cab.push(block(
        b,
        &[
            [0.03, 0.23, 0.50, 0.385, 0.405],
            [0.03, 0.23, 0.61, 0.360, 0.380],
        ],
        swatch::BLUE,
    ));
    // Its pane is paint, never water.
    cab.ground(GroundKind::Plain, |c| c == swatch::BLUE.0);
    m.try_add(budget, cab);
    let jib = swatch::OCHRE;
    let low = [[0.34, 0.46], [0.66, 0.54]];
    let foot = |x: f32, lift: f32| [x, 0.50 + 0.12 * lift, 0.36];
    let tip = |x: f32, lift: f32| [x, 0.96 + 0.035 * lift, 1.0];
    let chords: Vec<([f32; 3], [f32; 3])> = low
        .iter()
        .flat_map(|&[x0, x1]| [(foot(x0, 0.0), tip(x1, 0.0)), (foot(x0, 1.0), tip(x1, 1.0))])
        .collect();
    let radius = 0.022 * b.width();
    m.try_add(budget, members(b, &chords, radius, jib));
    for [x0, x1] in low {
        let bottom = [b.point_at(foot(x0, 0.0)), b.point_at(tip(x1, 0.0))];
        let top = [b.point_at(foot(x0, 1.0)), b.point_at(tip(x1, 1.0))];
        m.try_add(
            budget,
            truss::truss(bottom, top, 5, Pattern::Cross, 0.6 * radius, jib),
        );
    }
    m.try_add(
        budget,
        members(
            b,
            &[
                ([0.4, 0.64, 0.20], [0.46, 0.80, 0.60]),
                ([0.6, 0.64, 0.20], [0.54, 0.80, 0.60]),
                ([0.5, 0.985, 0.985], [0.5, 0.40, 0.985]),
            ],
            0.6 * radius,
            swatch::BLACK,
        ),
    );
    let block_hook = [[0.46, 0.54, 0.36, 0.96, 1.0], [0.46, 0.54, 0.42, 0.96, 1.0]];
    m.try_add(budget, block(b, &block_hook, swatch::BLACK));
}

/// The flat jetty tile: water with a timber jetty quad and head painted over it, one layer at
/// `y = 0`.
fn jetty_tile(b: Box3, budget: &mut Budget, m: &mut Model) {
    let mut canvas = Canvas::filled(b, swatch::WATER);
    let quad: [[f32; 2]; 4] = [
        pt(b, 0.70, 0.0),
        pt(b, 0.445, 0.46),
        pt(b, 0.495, 0.46),
        pt(b, 0.75, 0.0),
    ];
    canvas.paint_convex(&quad, swatch::WOOD);
    canvas.paint_rect(pt(b, 0.39, 0.46), pt(b, 0.55, 0.52), swatch::WOOD);
    m.try_add(budget, canvas.into_model());
}

/// The pier deck's top and underside, as shares of the box height.
const DECK: [f32; 2] = [0.66, 0.46];

/// A straight run of pier deck: its open (`+x`) and railed (`-x`) edges at the box shares `z`,
/// each as the `x` shares at the first and last of them.
struct Run {
    z: [f32; 2],
    open: [f32; 2],
    railed: [f32; 2],
}

impl Run {
    /// The point `along` (0 to 1) the run and `across` it from the open edge, at height share `y`.
    fn at(&self, b: Box3, along: f32, across: f32, y: f32) -> [f32; 3] {
        let mix = |[from, to]: [f32; 2], t: f32| from + (to - from) * t;
        let edges = [mix(self.open, along), mix(self.railed, along)];
        b.point_at([mix(edges, across), y, mix(self.z, along)])
    }

    /// A closed slab over the run between `across` shares, its two ends' `[under, top]` heights
    /// given apart.
    fn slab(&self, b: Box3, across: [f32; 2], ends: [[f32; 2]; 2], colour: Colour) -> Model {
        let [near, far] = ends;
        let ring = |k: usize| -> Vec<[f32; 3]> {
            let y = |end: [f32; 2]| if k == 0 { end[0] } else { end[1] };
            vec![
                self.at(b, 0.0, across[1], y(near)),
                self.at(b, 0.0, across[0], y(near)),
                self.at(b, 1.0, across[0], y(far)),
                self.at(b, 1.0, across[1], y(far)),
            ]
        };
        let mut model = Model::new();
        if let Ok(solid) = Solid::loft(&[ring(0), ring(1)], Caps::Both, SideShading::Faceted) {
            model.add(solid, colour, Look::Flat);
        }
        model
    }

    /// Two rails on `posts` posts along the railed edge, up to the box's top, over a deck whose
    /// top is at the two height shares `deck`.
    fn rail(&self, b: Box3, posts: u8, deck: [f32; 2], budget: &mut Budget, m: &mut Model) {
        let half = 0.02 * b.height();
        let rise = 1.0 - DECK[0];
        let height = |t: f32| deck[0] + (deck[1] - deck[0]) * t;
        for k in 0..posts {
            let t = (f32::from(k) + 0.5) / f32::from(posts);
            let base = self.at(b, t, 0.96, height(t) - 0.02);
            m.try_add(
                budget,
                post(
                    base,
                    (rise + 0.01) * b.height(),
                    1.4 * half,
                    swatch::DARK_WOOD,
                ),
            );
        }
        for lift in [rise, 0.5 * rise] {
            let at = |t: f32| {
                let [x, y, z] = self.at(b, t, 0.96, height(t) + lift);
                [x, y - half, z]
            };
            m.try_add(budget, strut(at(0.01), at(0.99), half, swatch::DARK_WOOD));
        }
    }

    /// A pair of piles under the deck, `along` the run.
    fn piles(&self, b: Box3, along: f32, budget: &mut Budget, m: &mut Model) {
        let mut pair = Model::new();
        let half = (0.12 * b.height()).min(0.03 * b.width());
        for across in [0.14, 0.86] {
            pair.push(post(
                self.at(b, along, across, 0.0),
                (DECK[1] + 0.01) * b.height(),
                half,
                swatch::DARK_WOOD.darker(0.2),
            ));
        }
        m.try_add(budget, pair);
    }
}

/// How many `step`-metre lengths fit `length`, from one to eight.
fn lengths(length: f32, step: f32) -> u8 {
    (1..=8u8)
        .take_while(|&k| k == 1 || f32::from(k) * step <= length + 0.01)
        .last()
        .unwrap_or(1)
}

/// The pier: deck and railing, then the bollards, the piles and a timber fender along the open
/// edge while the budget lasts.
fn pier(b: Box3, bollards: bool, budget: &mut Budget, m: &mut Model) {
    // One metre sideways for every two along, in shares of the width.
    let lean = (0.5 * b.length() / b.width()).min(0.75);
    let run = Run {
        z: [0.0, 1.0],
        open: [1.0 - lean, 1.0],
        railed: [0.0, lean],
    };
    let bays = lengths(b.length(), 4.0).min(2);
    m.try_add(
        budget,
        run.slab(b, [0.01, 1.0], [[DECK[1], DECK[0]]; 2], swatch::CONCRETE),
    );
    run.rail(b, 2 * bays, [DECK[0]; 2], budget, m);
    if bollards {
        let count = lengths(b.length(), 8.0);
        for k in 0..count {
            let [x, y, z] = run.at(b, (f32::from(k) + 0.5) / f32::from(count), 0.12, DECK[0]);
            let h = b.height();
            // A waisted iron bollard with a wide head.
            let rings = [(0.10, -0.01), (0.06, 0.14), (0.12, 0.22)].map(|(r, lift)| {
                (0..5u8)
                    .map(|i| {
                        let (sin, cos) = (-f32::from(i) * std::f32::consts::TAU / 5.0).sin_cos();
                        [x + r * h * sin, y + lift * h, z + r * h * cos]
                    })
                    .collect::<Vec<_>>()
            });
            let mut bollard = Model::new();
            if let Ok(solid) = Solid::loft(&rings, Caps::Both, SideShading::Faceted) {
                bollard.add(solid, swatch::BLACK, Look::Flat);
            }
            m.try_add(budget, bollard);
        }
    }
    for k in 0..bays {
        run.piles(b, (f32::from(k) + 0.5) / f32::from(bays), budget, m);
    }
    // The fender stops a hair short of the deck's ends, which lengths share with the next.
    let fender = Run {
        z: [HAIR, 1.0 - HAIR],
        ..run
    };
    m.try_add(
        budget,
        fender.slab(
            b,
            [0.0, 0.05],
            [[DECK[1] + 0.03, DECK[0] + 0.05]; 2],
            swatch::WOOD,
        ),
    );
}

/// The landward end of a pier: a gangway up from the ground at `-z`, then a deck bending toward `+x`.
fn pier_landing(b: Box3, budget: &mut Budget, m: &mut Model) {
    let deck = Run {
        z: [1.0, 0.5],
        open: [1.0, 0.67],
        railed: [0.33, 0.0],
    };
    let gangway = Run {
        z: [0.501, 0.0],
        open: [0.5, 0.5],
        railed: [0.0, 0.0],
    };
    m.try_add(
        budget,
        deck.slab(b, [0.0, 1.0], [[DECK[1], DECK[0]]; 2], swatch::CONCRETE),
    );
    m.try_add(
        budget,
        gangway.slab(
            b,
            [0.0, 1.0],
            [[DECK[1], DECK[0] - 0.005], [0.0, 0.06]],
            swatch::WOOD,
        ),
    );
    deck.rail(b, 3, [DECK[0]; 2], budget, m);
    gangway.rail(b, 2, [DECK[0], 0.06], budget, m);
    for along in [0.25, 0.75] {
        deck.piles(b, along, budget, m);
    }
}

/// A whole pier: one long deck from the shore, a faceted rock at its head and a lighthouse
/// standing on the rock to the top of the box.
fn pier_light(b: Box3, budget: &mut Budget, m: &mut Model) {
    let run = Run {
        z: [0.0, 0.885],
        open: [0.083, 0.864],
        railed: [0.0, 0.78],
    };
    let deck = run.slab(
        b,
        [0.0, 1.0],
        [[0.0, 0.06], [0.06, 0.125]],
        swatch::CONCRETE,
    );
    m.try_add(budget, deck);
    let (cx, cz) = (0.884, 0.931);
    // A ring of `sides` corners about the head, `rx` and `rz` shares of the box wide.
    let ring = |sides: u8, rx: f32, rz: f32, y: f32| {
        Round {
            axis: Axis::Y,
            centre: b.point_at([cx, y, cz]),
            radii: [rx * b.width(), rz * b.length()],
            sides: usize::from(sides),
            turn: 0.3,
        }
        .ring(0.0, 1.0)
    };
    let round = |sides: u8, [x0, z0]: [f32; 2], [x1, z1]: [f32; 2], y: [f32; 2], colour, look| {
        let mut model = Model::new();
        let rings = [ring(sides, x0, z0, y[0]), ring(sides, x1, z1, y[1])];
        if let Ok(solid) = Solid::loft(&rings, Caps::Both, SideShading::Faceted) {
            model.add(solid, colour, look);
        }
        model
    };
    let shaft_glow = Look::Emissive(EmissiveMaterial::night(LIGHTHOUSE_SHAFT_GLOW));
    for child in [
        round(
            7,
            [0.121, 0.075],
            [0.06, 0.035],
            [0.0, 0.42],
            swatch::ROCK,
            Look::Flat,
        ),
        round(
            6,
            [0.03, 0.0157],
            [0.022, 0.0115],
            [0.41, 0.88],
            swatch::WHITE,
            shaft_glow,
        ),
        round(
            6,
            [0.032, 0.0167],
            [0.012, 0.0063],
            [0.87, 1.0],
            swatch::RED,
            Look::Flat,
        ),
    ] {
        m.try_add(budget, child);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{
        CheckOpts, RecipeCase, RowSite, check_recipe, check_rows, corners_in, materials_in,
    };
    use stunt_core::world::OpenModelMesh;

    /// The model of `kind` in `size` before it is settled into its box.
    fn model(kind: Kind, size: [f32; 3]) -> Model {
        model_within(kind, size, 2000)
    }

    /// The model of `kind` in `size` at `budget`.
    fn model_within(kind: Kind, size: [f32; 3], budget: u32) -> Model {
        let site = Site {
            size,
            seed: 0,
            budget,
        };
        let mut m = Model::new();
        Harbour::build(
            &Params {
                kind,
                bollards: false,
            },
            &site,
            &mut m,
        );
        m
    }

    /// The mesh of `kind` in `size`, settled with [`Harbour::FIT`].
    fn mesh(kind: Kind, size: [f32; 3]) -> OpenModelMesh {
        model(kind, size).finish_with(size, Harbour::FIT)
    }

    /// Whether every corner of triangle `index` in `mesh` carries `colour`.
    fn painted(mesh: &OpenModelMesh, index: usize, colour: Colour) -> bool {
        mesh.corner_colours
            .get(index)
            .is_some_and(|corners| corners.iter().all(|c| *c == colour.0))
    }

    #[test]
    fn harbour_closed_kinds_fill_their_boxes_within_their_budgets() {
        let cases = [
            RecipeCase {
                label: "pier",
                params: Params {
                    kind: Kind::Pier,
                    bollards: false,
                },
                toml: r#"{ kind = "pier" }"#,
                flat: false,
            },
            RecipeCase {
                label: "pier landing",
                params: Params {
                    kind: Kind::PierLanding,
                    bollards: false,
                },
                toml: r#"{ kind = "pier_landing" }"#,
                flat: false,
            },
            RecipeCase {
                label: "pier light",
                params: Params {
                    kind: Kind::PierLight,
                    bollards: false,
                },
                toml: r#"{ kind = "pier_light" }"#,
                flat: false,
            },
        ];
        check_recipe::<Harbour>(
            &cases,
            &[(59, 0), (36, 0), (15, 0)],
            CheckOpts {
                fit: Harbour::FIT,
                closed_solids: true,
                allow_empty: false,
            },
        );
    }

    /// These kinds fill their boxes only at their rows' proportions.
    #[test]
    fn harbour_true_size_kinds_fill_their_own_boxes() {
        let cases: [(_, &[RowSite]); 3] = [
            (
                RecipeCase {
                    label: "breakwater",
                    params: Params {
                        kind: Kind::Breakwater,
                        bollards: false,
                    },
                    toml: r#"{ kind = "breakwater" }"#,
                    flat: false,
                },
                &[
                    ([75.0, 20.0, 80.0], (59, 1)),
                    ([75.0, 20.0, 80.0], (36, 1)),
                    ([75.0, 20.0, 80.0], (15, 1)),
                ],
            ),
            (
                RecipeCase {
                    label: "portal crane",
                    params: Params {
                        kind: Kind::PortalCrane,
                        bollards: false,
                    },
                    toml: r#"{ kind = "portal_crane" }"#,
                    flat: false,
                },
                &[([2.0, 5.44, 6.94], (232, 0))],
            ),
            (
                RecipeCase {
                    label: "pier with bollards",
                    params: Params {
                        kind: Kind::Pier,
                        bollards: true,
                    },
                    toml: r#"{ kind = "pier", bollards = true }"#,
                    flat: false,
                },
                &[([12.0, 1.5, 16.0], (8, 24)), ([6.0, 1.5, 4.0], (26, 24))],
            ),
        ];
        check_rows::<Harbour>(
            &cases,
            CheckOpts {
                fit: Harbour::FIT,
                closed_solids: true,
                allow_empty: false,
            },
        );
    }

    /// The concrete deck corners of a pier of `size` at its low or high `z` end, sorted by `x`.
    fn deck_end(size: [f32; 3], high: bool) -> Vec<f32> {
        let built = mesh(Kind::Pier, size);
        let end = if high { 0.5 } else { -0.5 } * size[2];
        let mut xs: Vec<f32> = (0..built.triangles.len())
            .filter(|&index| painted(&built, index, swatch::CONCRETE))
            .filter_map(|index| built.triangles.get(index))
            .flat_map(|(corners, _)| corners.iter())
            .filter(|p| (p[2] - end).abs() < 0.01)
            .map(|p| p[0])
            .collect();
        xs.sort_by(f32::total_cmp);
        xs.dedup_by(|a, b| (*a - *b).abs() < 0.01);
        xs
    }

    #[test]
    fn pier_lengths_laid_end_to_end_meet() {
        // The next length stands 2 m toward +x and 4 m toward +z; the far one, 8 m and 16 m.
        for (size, step) in [([6.0, 1.5, 4.0], 2.0), ([12.0, 1.5, 16.0], 8.0)] {
            let (low, high) = (deck_end(size, false), deck_end(size, true));
            assert_eq!(
                (low.len(), high.len()),
                (2, 2),
                "{size:?}: {low:?} {high:?}"
            );
            let built = mesh(Kind::Pier, size);
            for end in [-0.5, 0.5].map(|s| s * size[2]) {
                assert!(
                    corners_in(&built, swatch::CONCRETE)
                        .iter()
                        .any(|c| (c[2] - end).abs() <= 0.001),
                    "{size:?}: the deck misses its box's end at {end}"
                );
            }
            for (from, to) in low.iter().zip(&high) {
                assert!(
                    (from + step - to).abs() <= 0.001,
                    "{size:?}: {low:?} {high:?}"
                );
            }
        }
    }

    #[test]
    fn the_portal_crane_jib_rises_toward_the_nose() {
        let size = [8.0, 22.0, 28.0];
        let mesh = mesh(Kind::PortalCrane, size);
        let corners: Vec<[f32; 3]> = mesh
            .triangles
            .iter()
            .zip(&mesh.corner_colours)
            .filter(|(_, colours)| colours.iter().all(|c| *c == swatch::OCHRE.0))
            .flat_map(|((corners, _), _)| corners.iter().copied())
            .collect();
        let top_of = |pick: fn(f32) -> bool| {
            corners
                .iter()
                .filter(|p| pick(p[2]))
                .map(|p| p[1])
                .fold(f32::NEG_INFINITY, f32::max)
        };
        assert!(top_of(|z| z > 12.0) > top_of(|z| z < 0.0) + 5.0);
        let peak = mesh
            .triangles
            .iter()
            .flat_map(|(corners, _)| corners.iter())
            .fold([0.0, f32::NEG_INFINITY, 0.0], |best, p| {
                if p[1] > best[1] { *p } else { best }
            });
        assert!(
            peak[2] > 12.0,
            "the jib tip is not the highest point: {peak:?}"
        );
    }

    #[test]
    fn harbour_flat_kind_fills_its_box_within_its_budget() {
        let cases = [RecipeCase {
            label: "jetty-tile",
            params: Params {
                kind: Kind::JettyTile,
                bollards: false,
            },
            toml: r#"{ kind = "jetty_tile" }"#,
            flat: true,
        }];
        check_recipe::<Harbour>(
            &cases,
            &[(9, 0)],
            CheckOpts {
                fit: Harbour::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn breakwater_mounds_stay_below_half_the_light() {
        let size = [75.0, 20.0, 80.0];
        let built = mesh(Kind::Breakwater, size);
        for (index, (tri, _)) in built.triangles.iter().enumerate() {
            if !painted(&built, index, swatch::RED) && !painted(&built, index, BOLLARD) {
                for p in tri {
                    assert!(
                        p[1] < 10.0,
                        "corner {p:?} reaches {} m, over half the 20 m box height",
                        p[1]
                    );
                }
            }
        }
        // The tallest design height, `ARM`'s 0.452, stays under half the light's full height.
    }

    #[test]
    fn breakwater_quay_and_arm_run_along_z() {
        let size = [75.0, 20.0, 80.0];
        let built = model(Kind::Breakwater, size);
        let bounds = built.bounds().expect("breakwater bounds");
        let span = bounds.size();
        assert!(
            span[2] > span[0],
            "breakwater is strictly z-long before settling: {span:?}"
        );
        let finished = built.finish_with(size, Harbour::FIT);
        let mut z_lo = f32::INFINITY;
        let mut z_hi = f32::NEG_INFINITY;
        let mut arm_tip_z = f32::NEG_INFINITY;
        for (index, (tri, _)) in finished.triangles.iter().enumerate() {
            for p in tri {
                z_lo = z_lo.min(p[2]);
                z_hi = z_hi.max(p[2]);
            }
            if painted(&finished, index, QUAY_STONE) {
                for p in tri {
                    assert!(p[0] > 0.0, "quay corner {p:?} is not at mesh +x");
                }
            }
            if painted(&finished, index, swatch::ROCK)
                || painted(&finished, index, swatch::OLIVE_DRAB)
            {
                for p in tri {
                    arm_tip_z = arm_tip_z.max(p[2]);
                }
            }
        }
        assert!(
            (z_hi - z_lo - size[2]).abs() <= size[2] * 0.01,
            "mesh z-extent {} equals the box length {}",
            z_hi - z_lo,
            size[2]
        );
        assert!(
            (arm_tip_z - z_lo) > 0.9 * size[2],
            "arm tip z {arm_tip_z} is past 0.9 of the box length from {z_lo}"
        );
    }

    /// The moss goes where it did before the rubble grew to its box's height.
    #[test]
    fn breakwater_moss_keeps_its_facets() {
        for (budget, want) in [(590, 14), (200, 6)] {
            let built = model_within(Kind::Breakwater, [75.0, 20.0, 80.0], budget)
                .finish_with([75.0, 20.0, 80.0], Harbour::FIT);
            let olive = (0..built.triangles.len())
                .filter(|&index| painted(&built, index, swatch::OLIVE_DRAB))
                .count();
            assert_eq!(olive, want, "budget {budget}");
        }
    }

    #[test]
    fn breakwater_signed_volume_is_positive() {
        let built = mesh(Kind::Breakwater, [75.0, 20.0, 80.0]);
        let mut volume = 0.0f32;
        for (tri, _) in &built.triangles {
            let [a, b, c] = *tri;
            let cross = [
                b[1] * c[2] - b[2] * c[1],
                b[2] * c[0] - b[0] * c[2],
                b[0] * c[1] - b[1] * c[0],
            ];
            volume += (a[0] * cross[0] + a[1] * cross[1] + a[2] * cross[2]) / 6.0;
        }
        assert!(volume > 0.0, "signed volume {volume} is not positive");
    }

    #[test]
    fn a_far_budget_keeps_the_harbour_and_sheds_only_boulders() {
        let size = [75.0, 20.0, 80.0];
        let near = model_within(Kind::Breakwater, size, 360);
        let far = model_within(Kind::Breakwater, size, 200);
        assert_eq!(near.tris(), 240);
        assert_eq!(far.tris(), 192);
        let far = far.finish_with(size, Harbour::FIT);
        for colour in [
            swatch::WATER,
            QUAY_STONE,
            swatch::ROCK,
            swatch::RED,
            swatch::WOOD,
        ] {
            assert!(
                (0..far.triangles.len()).any(|index| painted(&far, index, colour)),
                "the far stand-in lost {colour:?}"
            );
        }
    }

    #[test]
    fn the_pier_lighthouse_shaft_glows_at_night() {
        let built = mesh(Kind::PierLight, [20.0, 20.0, 80.0]);
        let white = materials_in(&built, swatch::WHITE);
        let glow = EmissiveMaterial::night(LIGHTHOUSE_SHAFT_GLOW);
        assert!(!white.is_empty() && white.iter().all(|(_, _, m)| *m == glow));
        for colour in [swatch::RED, swatch::ROCK] {
            let bare = materials_in(&built, colour);
            assert!(!bare.is_empty() && bare.iter().all(|(_, slot, _)| *slot == 0));
        }
    }

    #[test]
    fn jetty_tile_is_one_upward_layer_with_the_timber_share() {
        let size = [160.0, 0.0, 160.0];
        let built = mesh(Kind::JettyTile, size);
        let box_area = size[0] * size[2];
        let mut total = 0.0f32;
        let mut timber = 0.0f32;
        for (index, (tri, _)) in built.triangles.iter().enumerate() {
            for p in tri {
                assert_eq!(p[1], 0.0, "jetty tile corner {p:?} is off y = 0");
            }
            let [a, b, c] = *tri;
            let cross_y = (b[2] - a[2]) * (c[0] - a[0]) - (b[0] - a[0]) * (c[2] - a[2]);
            assert!(cross_y > 0.0, "triangle {index} does not wind upward");
            let area = 0.5 * ((b[0] - a[0]) * (c[2] - a[2]) - (b[2] - a[2]) * (c[0] - a[0])).abs();
            total += area;
            if painted(&built, index, swatch::WOOD) {
                timber += area;
            }
        }
        assert!(
            (total - box_area).abs() <= 1e-3 * box_area,
            "tile area {total} differs from the box area {box_area}"
        );
        // Jetty quad: a 0.05-wide trapezoid 0.46 long (0.023); head: 0.16 by 0.06 (0.0096).
        let want = 0.023 + 0.0096;
        let got = timber / box_area;
        assert!(
            (got - want).abs() <= 1e-3,
            "timber covers {got} of the tile, want {want}"
        );
    }

    #[test]
    fn a_mound_lies_in_the_foot_rectangle_around_its_run() {
        let b = Box3::from_size([75.0, 20.0, 80.0]).expect("mound test box");
        let a = [0.40, 0.70];
        let end = [0.37, 0.86];
        let half_width = 0.08;
        let [ax, az] = pt(b, a[0], a[1]);
        let [bx, bz] = pt(b, end[0], end[1]);
        let (dx, dz) = (bx - ax, bz - az);
        let length = dx.hypot(dz);
        let along = [dx / length, dz / length];
        let across = [-along[1], along[0]];
        let half_m = half_width * b.size()[0].min(b.size()[2]);
        let tol = 1e-3;
        for (solid, _) in mound_sides(b, a, end, half_width, 0.26) {
            for p in &solid.verts {
                let rel = [p[0] - ax, p[2] - az];
                let run = rel[0] * along[0] + rel[1] * along[1];
                let side = rel[0] * across[0] + rel[1] * across[1];
                assert!(
                    (-tol..=length + tol).contains(&run),
                    "corner {p:?} runs {run} along the mound, outside 0..{length}"
                );
                assert!(
                    (-half_m - tol..=half_m + tol).contains(&side),
                    "corner {p:?} sits {side} across the mound, outside ±{half_m}"
                );
            }
        }
    }
}
