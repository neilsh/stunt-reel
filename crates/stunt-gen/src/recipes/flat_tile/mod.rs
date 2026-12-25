//! Flat ground tiles (#2354), painted in layers with [`Canvas`], and bending roads.
//!
//! A grass field with a sand-rimmed pond and asphalt track, a six-stripe threshold, two centre
//! dashes, farmland with a farmstead (#2948), two road-loop stand-ins (#2950) and the far views
//! of the diagonal highway (#2888).
//! Roads and the bending roads of the interchanges (#2886), and the flat highways, coasts,
//! links, curves and roundabouts (#3450).
//! Fields, pools and beach mats (#3451).

use serde::Deserialize;

use crate::prelude::*;

mod airfield;
mod bands;
mod curve;
mod fields;
mod footprints;
mod ground;
mod inside;
mod link;
mod patches;
mod pieces;
mod plan;
mod plans;
mod road;
mod scenes;

pub use airfield::Plan;
pub use bands::{Band, BandColour};
pub use curve::Curve;
pub use fields::Shape;
pub use ground::Outline;
pub use inside::Inside;
pub use link::Mouth;
pub use patches::Layout;
pub use plan::Style;
pub use plans::{Drawing, Footprint};
pub use road::End;
pub use scenes::Scene;

/// The flat tile recipe.
#[derive(Clone, Copy, Debug)]
pub struct FlatTile;

/// Which flat tile a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A grass field with a sand-rimmed pond and an asphalt track.
    PondField,
    /// Six white threshold stripes.
    Threshold,
    /// Two white centre dashes.
    CentreDashes,
    /// A patchwork of fields with a farmstead near the middle.
    Farmland,
    /// A road running diagonally from the `-x, -z` corner to the `+x, +z` corner, its ends flat
    /// on the two `z` sides so that tiles chain. It is as wide along `x` as the box is wider
    /// than long.
    HighwayDiagonal,
    /// A road loop open at one side, with the pair of lanes that leaves it.
    RoadLoop,
    /// The road loop between the ends of two airfields.
    AirfieldLoop,
    /// A road from one end to another, bent, `straight` or `slant`, with an optional stub;
    /// `straight` also takes two or three separate roads.
    Road,
    /// Areas named by the sides' spans they join, over an optional base colour.
    Bands,
    /// A road joining two openings, marked in a style.
    Link,
    /// Two curved carriageways.
    Curve,
    /// The tile's own areas and lines, in shares of the box.
    Patches,
    /// A far view in thin lines: a broken diamond with thin arms.
    Roundabout,
    /// A named drawn plan.
    Drawn,
    /// A named drawn footprint.
    Footprint,
    /// A patch of growth inside a rim of its trim colour.
    Patch,
    /// Water in an irregular outline.
    Pool,
    /// A fringed beach mat with a trim diamond.
    Mat,
    /// Ground of one colour, whole or in a shape.
    Field,
    /// A checker of paving panels.
    Slab,
    /// A named layout, some of it standing off the ground.
    Scene,
    /// An airfield compound, runway, designator or rail yard.
    Airfield,
    /// An apron: aircraft stands or tie-downs.
    Apron,
    /// A taxiway spur past a runway's end, with a holding position.
    Spur,
    /// Grass with a windsock's segmented circle.
    WindsockCircle,
}

/// Extras of a flat tile.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Feature {
    /// A `road` with no painted lines.
    Plain,
    /// A `road` whose sides run straight from cut to cut, with no bend.
    Straight,
    /// A stubbed `road` whose stub widens into the road on one side.
    Flare,
    /// A `road` between opposite faces that leaves its first face square for a quarter of the
    /// way across, then bends one way only to its second face.
    Slant,
    /// A straight `road` with only short centre dashes and no edge lines.
    Dashes,
    /// A `roundabout` drawn as thin lines, with no paving, or a `curve` with its lines.
    Lines,
    /// A `curve` mirrored across its square's `z`.
    Mirror,
}

/// What a flat tile row says.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which tile it is.
    pub kind: Kind,
    /// A `road`'s first end, its second, and a stub's end if it has one; under `straight`, four
    /// or six ends are pairs, one for each road.
    #[serde(default)]
    pub road: Vec<End>,
    /// Extras, on a `road` only, except `lines` on a `roundabout` or a `curve`, and `mirror` on a
    /// `curve`.
    #[serde(default)]
    pub features: Vec<Feature>,
    /// A `bands` tile's bands.
    #[serde(default)]
    pub bands: Vec<Band>,
    /// The colour under a `bands` tile's bands; bare ground without one.
    #[serde(default)]
    pub base: Option<BandColour>,
    /// The seed a `bands` tile zigzags its edges with; straight without one.
    #[serde(default)]
    pub jag: Option<u32>,
    /// A `bands` tile's outlines inside the tile, in place of the edges of the gaps they name.
    #[serde(default)]
    pub inside: Option<Inside>,
    /// How many centre dashes a `dashes` road draws, four without it.
    #[serde(default)]
    pub dash_count: Option<u8>,
    /// A `link`'s two openings.
    #[serde(default)]
    pub link: Vec<Mouth>,
    /// The lines of a `link`.
    #[serde(default)]
    pub style: Option<Style>,
    /// Which curve a `curve` draws.
    #[serde(default)]
    pub curve: Option<Curve>,
    /// Which layout a `patches` tile draws.
    #[serde(default)]
    pub layout: Option<Layout>,
    /// Which drawing a `drawn` tile draws.
    #[serde(default)]
    pub drawing: Option<Drawing>,
    /// Which footprint a `footprint` tile draws.
    #[serde(default)]
    pub footprint: Option<Footprint>,
    /// Which outline a `patch` or a `pool` draws.
    #[serde(default)]
    pub outline: Option<Outline>,
    /// Which scene a `scene` tile draws.
    #[serde(default)]
    pub scene: Option<Scene>,
    /// The part of its box a `field` covers; all of it without one.
    #[serde(default)]
    pub shape: Option<Shape>,
    /// Whether a `field` is laid in strips of two shades.
    #[serde(default)]
    pub furrows: bool,
    /// The main colour of a `patch`, a `pool`, a `mat`, a `field` or a `slab`.
    #[serde(default)]
    pub ground: Option<BandColour>,
    /// Their second colour: a rim, or a mat's panel.
    #[serde(default)]
    pub trim: Option<BandColour>,
    /// Which layout an `airfield` or `apron` tile draws.
    #[serde(default)]
    pub plan: Option<Plan>,
}

impl Recipe for FlatTile {
    const NAME: &'static str = "flat_tile";
    const FLOOR: u32 = 200;
    const FIT: FitMode = FitMode::Exact;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let Ok(bounds) = site.box3() else {
            return;
        };
        let size = bounds.size();
        let (sx, sz) = (size[0], size[2]);
        let s = sx.min(sz);
        let mut c = Canvas::blank(bounds);
        match p.kind {
            Kind::PondField => {
                // Shares of the box's x and z. The prop sheet draws the mesh turned, so the tip
                // at the box's (0, 1) corner shows top right, like the game's.
                let egg = [
                    (0.0, 1.0),
                    (0.06, 0.78),
                    (0.22, 0.52),
                    (0.46, 0.28),
                    (0.70, 0.14),
                    (1.0, 0.21),
                    (1.0, 0.31),
                    (0.84, 0.60),
                    (0.62, 0.74),
                    (0.30, 0.94),
                ];
                let outline: Vec<[f32; 2]> = egg.iter().map(|&(u, v)| at(bounds, u, v)).collect();
                let Ok(profile) = Profile::poly(&outline) else {
                    return;
                };
                // The egg is convex, so paint its cleaned outline as one piece rather than
                // letting `paint_profile` ear-clip it into eight tessellating triangles.
                c.paint_convex(profile.points(), swatch::GRASS);
                let centre = at(bounds, 0.42, 0.58);
                c.paint_convex(&octagon(centre, 0.13 * s), swatch::SAND);
                c.paint_convex(&octagon(centre, 0.10 * s), swatch::WATER);
                let line = [
                    at(bounds, 0.44, 0.48),
                    at(bounds, 0.56, 0.20),
                    at(bounds, 0.62, 0.0),
                ];
                let path = Path::new(&line);
                c.strip(
                    &path,
                    (-0.01 * s, 0.01 * s),
                    (0.0, path.total_length()),
                    swatch::ASPHALT,
                );
            }
            Kind::Threshold => {
                for k in 0..=5u8 {
                    let v0 = 2.0 * f32::from(k) / 11.0;
                    let v1 = (2.0 * f32::from(k) + 1.0) / 11.0;
                    c.paint_rect(at(bounds, 0.0, v0), at(bounds, 1.0, v1), swatch::WHITE);
                }
            }
            Kind::Farmland => farmland(bounds, m),
            Kind::HighwayDiagonal => {
                m.push(highway_diagonal(bounds));
            }
            Kind::RoadLoop => road_loop(&mut c, bounds, (0.0, 1.0)),
            Kind::AirfieldLoop => {
                road_loop(&mut c, bounds, (0.375, 0.625));
                airfield_ends(&mut c, bounds);
            }
            Kind::Road => {
                let plain = p.features.contains(&Feature::Plain);
                let flare = p.features.contains(&Feature::Flare);
                let run = if p.features.contains(&Feature::Straight) {
                    road::Run::Straight
                } else if p.features.contains(&Feature::Slant) {
                    road::Run::Slant
                } else {
                    road::Run::Bent
                };
                let dashes = p
                    .features
                    .contains(&Feature::Dashes)
                    .then(|| p.dash_count.unwrap_or(4));
                m.push(road::paint(bounds, &p.road, plain, run, flare, dashes));
            }
            Kind::Bands => {
                m.push(bands::paint(bounds, p.base, &p.bands, p.jag, p.inside));
            }
            Kind::Roundabout => {
                m.push(roundabout_lines(bounds));
            }
            Kind::Link => {
                let style = p.style.unwrap_or(Style::Plain);
                m.push(link::paint(bounds, &p.link, style));
            }
            Kind::Curve => {
                if let Some(curve) = p.curve {
                    let mirror = p.features.contains(&Feature::Mirror);
                    let lines = p.features.contains(&Feature::Lines);
                    m.push(curve::paint(bounds, curve, mirror, lines));
                }
            }
            Kind::Patches => {
                if let Some(layout) = p.layout {
                    m.push(patches::paint(bounds, layout));
                }
            }
            Kind::Drawn | Kind::Footprint => {
                m.push(plans::paint(bounds, p.drawing, p.footprint));
            }
            Kind::Patch | Kind::Pool => {
                if let (Some(outline), Some(main)) =
                    (p.outline, p.ground.and_then(BandColour::colour))
                {
                    let trim = p.trim.and_then(BandColour::colour);
                    let mut tile = ground::outlined(bounds, outline, main, trim);
                    // A patch is growth; a pool's water is marked below.
                    if p.kind == Kind::Patch {
                        tile.ground(GroundKind::Grass, |_| true);
                    }
                    m.push(tile);
                }
            }
            Kind::Field | Kind::Slab => {
                if let Some(main) = p.ground.and_then(BandColour::colour) {
                    let mut tile = if p.kind == Kind::Slab {
                        fields::slab(bounds, main)
                    } else {
                        fields::field(bounds, main, p.shape, p.furrows)
                    };
                    mark_as(&mut tile, p.ground, main);
                    m.push(tile);
                }
            }
            Kind::Scene => {
                if let Some(scene) = p.scene {
                    m.push(scenes::paint(bounds, scene));
                }
            }
            Kind::Mat => {
                if let Some(main) = p.ground.and_then(BandColour::colour) {
                    let trim = p.trim.and_then(BandColour::colour);
                    let mut tile = ground::mat(bounds, main, trim);
                    // A mat's blue would otherwise ripple as water.
                    tile.ground(GroundKind::Plain, |_| true);
                    m.push(tile);
                }
            }
            Kind::CentreDashes => {
                c.paint_rect(at(bounds, 0.0, 0.0), at(bounds, 0.375, 1.0), swatch::WHITE);
                c.paint_rect(at(bounds, 0.625, 0.0), at(bounds, 1.0, 1.0), swatch::WHITE);
            }
            Kind::Airfield | Kind::Apron | Kind::Spur | Kind::WindsockCircle => {
                if let Some(plan) = p.plan {
                    let mut budget = site.budget();
                    m.push(airfield::paint(bounds, plan, &mut budget));
                }
            }
        }
        m.push(c.into_model());
        m.ground_swatches()
            .ground(GroundKind::Water, |c| {
                c == swatch::WATER.0 || c == swatch::SEA.0
            })
            // The legacy road grey.
            .ground(GroundKind::Tarmac, |c| c == LEGACY_ROAD.0)
            .ground(GroundKind::Tarmac, |c| c == swatch::ROAD_DASH.0)
            // The plans' and footprints' concrete and paving.
            .ground(GroundKind::Tarmac, |c| {
                [plans::CONCRETE, plans::PAVING_WARM, plans::PAVING_JOINT]
                    .iter()
                    .any(|p| c == p.0)
            })
            // The farmland's pasture and yard; its crops keep their colour's look.
            .ground(GroundKind::Grass, |c| {
                c == swatch::FOLIAGE_DARK.0 || c == swatch::FOLIAGE_DARK.darker(0.25).0
            });
    }

    fn check(p: &Params) -> Result<(), RecipeError> {
        let refuse = |why: &str| Err(RecipeError::invalid(why.to_owned()));
        let has = |feature| p.features.contains(&feature);
        if p.kind != Kind::Bands
            && (!p.bands.is_empty() || p.base.is_some() || p.jag.is_some() || p.inside.is_some())
        {
            return refuse("bands, base, jag and inside belong to the bands kind");
        }
        if let Some(inside) = p.inside {
            if p.jag.is_some() {
                return refuse("inside takes no jag");
            }
            let fits = |&(band, gap, _): &inside::Run| {
                p.bands.get(band).is_some_and(|b| gap < b.span_count())
            };
            if !inside.runs().iter().all(fits) {
                return refuse("inside names a gap the bands lack");
            }
        }
        if p.kind != Kind::Link && (!p.link.is_empty() || p.style.is_some()) {
            return refuse("link and style belong to the link kind");
        }
        if p.kind != Kind::Curve && p.curve.is_some() {
            return refuse("curve belongs to the curve kind");
        }
        if p.kind != Kind::Patches && p.layout.is_some() {
            return refuse("layout belongs to the patches kind");
        }
        if p.kind != Kind::Drawn && p.drawing.is_some() {
            return refuse("drawing belongs to the drawn kind");
        }
        if p.kind != Kind::Footprint && p.footprint.is_some() {
            return refuse("footprint belongs to the footprint kind");
        }
        let painted = matches!(p.kind, Kind::Patch | Kind::Pool | Kind::Mat);
        let ground_kind = painted || matches!(p.kind, Kind::Field | Kind::Slab);
        if !painted && (p.outline.is_some() || p.trim.is_some()) {
            return refuse("outline and trim belong to the patch, pool and mat kinds");
        }
        if p.kind == Kind::Pool && p.trim.is_some() {
            return refuse("a pool has no trim");
        }
        if ground_kind != p.ground.is_some() {
            return refuse("a patch, pool, mat, field or slab, and only they, name their ground");
        }
        if p.kind != Kind::Field && (p.shape.is_some() || p.furrows) {
            return refuse("shape and furrows belong to the field kind");
        }
        if (p.kind == Kind::Scene) != p.scene.is_some() {
            return refuse("a scene, and only it, names its scene");
        }
        if matches!(p.kind, Kind::Patch | Kind::Pool) != p.outline.is_some() {
            return refuse("a patch and a pool, and only they, name their outline");
        }
        if !matches!(
            p.kind,
            Kind::Airfield | Kind::Apron | Kind::Spur | Kind::WindsockCircle
        ) && p.plan.is_some()
        {
            return refuse("plan belongs to the airfield, apron, spur and windsock kinds");
        }
        if p.dash_count.is_some() && !(p.kind == Kind::Road && has(Feature::Dashes)) {
            return refuse("dash_count belongs to a dashes road");
        }
        if p.kind != Kind::Road && !p.road.is_empty() {
            return refuse("road belongs to the road kind");
        }
        if !matches!(p.kind, Kind::Road | Kind::Roundabout | Kind::Curve) && !p.features.is_empty()
        {
            return refuse("this kind takes no features");
        }
        match p.kind {
            Kind::Bands if p.bands.is_empty() => refuse("a bands tile names at least one band"),
            Kind::Link if p.link.len() != 2 || p.style.is_none() => {
                refuse("a link names two openings and a style")
            }
            Kind::Curve if p.curve.is_none() => refuse("a curve names its curve"),
            Kind::Curve
                if p.features
                    .iter()
                    .any(|f| !matches!(f, Feature::Lines | Feature::Mirror)) =>
            {
                refuse("a curve takes lines and mirror only")
            }
            Kind::Patches if p.layout.is_none() => refuse("a patches tile names its layout"),
            Kind::Drawn if p.drawing.is_none() => refuse("a drawn tile names its drawing"),
            Kind::Footprint if p.footprint.is_none() => {
                refuse("a footprint tile names its footprint")
            }
            Kind::Airfield | Kind::Apron | Kind::Spur | Kind::WindsockCircle
                if p.plan.is_none() =>
            {
                refuse("an airfield, apron, spur or windsock tile names its plan")
            }
            Kind::Airfield | Kind::Apron | Kind::Spur | Kind::WindsockCircle
                if p.plan.is_some_and(|plan| plan.kind() != p.kind) =>
            {
                refuse("the plan belongs to another kind")
            }
            Kind::Roundabout if p.features != [Feature::Lines] => {
                refuse("a roundabout names lines for now")
            }
            Kind::Road => check_road(p),
            _ => Ok(()),
        }
    }
}

/// Gives a field or slab of `main` and its darker shade the ground pattern `name` stands for.
fn mark_as(model: &mut Model, name: Option<BandColour>, main: Colour) {
    let kind = match name {
        Some(BandColour::Water | BandColour::Sea) => GroundKind::Water,
        Some(BandColour::Sand | BandColour::Beige | BandColour::Wheat) => GroundKind::Sand,
        Some(BandColour::Road | BandColour::Stone | BandColour::Dash) => GroundKind::Tarmac,
        Some(BandColour::Earth) => GroundKind::Plain,
        _ => GroundKind::Grass,
    };
    model.ground(kind, |c| c == main.0 || c == main.darker(0.1).0);
}

/// The checks of a `road` row's ends and features.
fn check_road(p: &Params) -> Result<(), RecipeError> {
    let refuse = |why: &str| Err(RecipeError::invalid(why.to_owned()));
    let has = |feature| p.features.contains(&feature);
    if has(Feature::Lines) || has(Feature::Mirror) {
        return refuse("lines and mirror do not belong to a road");
    }
    if has(Feature::Dashes) {
        if !has(Feature::Straight) {
            return refuse("dashes need a straight road");
        }
        if has(Feature::Plain) {
            return refuse("a dashes road is not plain");
        }
        if p.road.len() != 2 {
            return refuse("a dashes road names two ends");
        }
    }
    if has(Feature::Slant) {
        if has(Feature::Straight) || has(Feature::Flare) {
            return refuse("a slant road is neither straight nor a flare");
        }
        let opposite = matches!(
            p.road.as_slice(),
            [a, b] if matches!((a.face(), b.face()), (Some((axis_a, face_a)), Some((axis_b, face_b))) if axis_a == axis_b && face_a != face_b)
        );
        if !opposite {
            return refuse("a slant road names two ends on opposite faces");
        }
    }
    if has(Feature::Flare) && p.road.len() != 3 {
        return refuse("a flare road names three ends");
    }
    if has(Feature::Straight) {
        if !matches!(p.road.len(), 2 | 3 | 4 | 6) {
            return refuse("a straight road names two, three, four or six ends");
        }
    } else if !(2..=3).contains(&p.road.len()) {
        return refuse("a road names two ends, or three with a stub");
    }
    Ok(())
}

/// The longest diagonal highway box, in metres of `z`, that still shows road markings.
const MARKED_UP_TO_M: f32 = 12.0;
/// A diagonal highway marking's width along `x`, in metres.
const MARKING_M: f32 = 0.17;
/// An edge line's inset from the road's side, as a share of the road's width.
const EDGE_INSET: f32 = 0.11;
/// A centre dash's length and the gap after it, in metres of `z`.
const DASH_M: f32 = 1.0;

/// The roundabout far view's line centrelines, as box shares `(u, v)` of each end.
///
/// The diamond's corners are W `(0.32, 0.5)`, N `(0.55, 0.06)`, E `(0.78, 0.5)` and
/// S `(0.55, 0.94)`.
/// Each edge runs from 0.06 to 0.94 of the way along it, so the diamond breaks at every corner.
/// Five arms leave the box sides flush (`u = 0` and `u = 1` at `v = 37/48`, `v = 0` at
/// `u = 9/48` and `u = 24/48`, `v = 1` at `u = 27/48`, in 48ths) and stop short of the joint
/// each would meet: the west and east arms short of the S-W and E-S edges, the diagonal arm
/// from `v = 0` short of the W-N edge, and the two stubs from `v = 0` and `v = 1` short of
/// the N and S corners, so no two segments overlap.
const ROUNDABOUT_LINES: [[[f32; 2]; 2]; 9] = [
    // The diamond: W-N, N-E, E-S and S-W.
    [[0.3338, 0.4736], [0.5362, 0.0864]],
    [[0.5638, 0.0864], [0.7662, 0.4736]],
    [[0.7662, 0.5264], [0.5638, 0.9136]],
    [[0.5362, 0.9136], [0.3338, 0.5264]],
    // The west and east arms, each horizontal at `v = 37/48`.
    [[0.0, 37.0 / 48.0], [0.447, 37.0 / 48.0]],
    [[0.653, 37.0 / 48.0], [1.0, 37.0 / 48.0]],
    // The diagonal arm from `v = 0`, short of the W-N edge.
    [[9.0 / 48.0, 0.0], [0.425, 0.269]],
    // The stub from `v = 0`, short of the N corner.
    [[24.0 / 48.0, 0.0], [0.545, 0.047]],
    // The stub from `v = 1`, short of the S corner.
    [[27.0 / 48.0, 1.0], [0.552, 0.953]],
];

/// Paints the roundabout's far view as thin lines 0.4 m wide, ends cut square.
///
/// No paving and no grass: the segments stop short of every joint, so no two lie on each other.
fn roundabout_lines(bounds: Box3) -> Model {
    let mut c = road::Paving::new(bounds);
    for [a, b] in ROUNDABOUT_LINES {
        let (pa, pb) = (at(bounds, a[0], a[1]), at(bounds, b[0], b[1]));
        let d = [pb[0] - pa[0], pb[1] - pa[1]];
        let len = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-6);
        let n = [-d[1] / len * 0.2, d[0] / len * 0.2];
        c.quad(
            [
                [pa[0] - n[0], pa[1] - n[1]],
                [pb[0] - n[0], pb[1] - n[1]],
                [pb[0] + n[0], pb[1] + n[1]],
                [pa[0] + n[0], pa[1] + n[1]],
            ],
            swatch::ROAD,
        );
    }
    c.into_model()
}

/// Paints asphalt, with yellow edge lines and grey centre dashes on a short box. The long far
/// boxes stay plain, since thin lines turn a distant road bright.
fn highway_diagonal(bounds: Box3) -> Model {
    let [sx, _, sz] = bounds.size();
    // A box no wider than it is long leaves no width to derive: keep the road visible.
    let width = if sx > sz { sx - sz } else { 0.6 * sx };
    // A slanted stripe `wide` metres along `x`, starting `from` metres in from the road's
    // `-x` side, over the share `v0..v1` of the box's length.
    let stripe = |from: f32, wide: f32, v0: f32, v1: f32| {
        let corner = |x: f32, v: f32| [x - 0.5 * sx + v * (sx - width), (v - 0.5) * sz];
        [
            corner(from, v0),
            corner(from + wide, v0),
            corner(from + wide, v1),
            corner(from, v1),
        ]
    };
    let mut c = road::Paving::new(bounds);
    if sz > MARKED_UP_TO_M {
        c.quad(stripe(0.0, width, 0.0, 1.0), swatch::ASPHALT);
        return c.into_model();
    }
    // The stripes lie side by side, so that no piece lies on another.
    let line = 0.5 * MARKING_M;
    let [left, right] = [EDGE_INSET, 1.0 - EDGE_INSET].map(|at| at * width);
    let middle = 0.5 * width;
    let mut lay = |[from, to]: [f32; 2], [z0, z1]: [f32; 2], colour| {
        c.quad(stripe(from, to - from, z0 / sz, z1 / sz), colour);
    };
    for (lane, colour) in [
        ([0.0, left - line], swatch::ASPHALT),
        ([left - line, left + line], swatch::YELLOW),
        ([left + line, middle - line], swatch::ASPHALT),
        ([middle + line, right - line], swatch::ASPHALT),
        ([right - line, right + line], swatch::YELLOW),
        ([right + line, width], swatch::ASPHALT),
    ] {
        lay(lane, [0.0, sz], colour);
    }
    let centre = [middle - line, middle + line];
    // Half a gap at each end, so the spacing carries across a chain of tiles.
    let starts = (0..u8::MAX).map(|k| DASH_M * (0.5 + 2.0 * f32::from(k)));
    let mut bare = 0.0;
    for start in starts.take_while(|start| start + DASH_M <= sz) {
        lay(centre, [bare, start], swatch::ASPHALT);
        bare = start + DASH_M;
        lay(centre, [start, bare], swatch::ROAD_DASH);
    }
    lay(centre, [bare, sz], swatch::ASPHALT);
    c.into_model()
}

/// A farmland patch as `[left, top, right, bottom]` in fourteenths of the box.
type Plot = [u8; 4];

/// The green pasture.
const PASTURE: [Plot; 14] = [
    [6, 0, 8, 2],
    [5, 2, 9, 5],
    [12, 3, 14, 5],
    [4, 5, 6, 6],
    [7, 5, 8, 6],
    [9, 5, 14, 6],
    [0, 6, 2, 8],
    [4, 6, 6, 7],
    [9, 6, 12, 7],
    [4, 7, 7, 9],
    [8, 8, 12, 10],
    [2, 9, 7, 12],
    [8, 10, 13, 13],
    [2, 12, 5, 14],
];

/// The ripe fields.
const WHEAT: [Plot; 12] = [
    [3, 1, 6, 2],
    [8, 1, 11, 2],
    [10, 2, 12, 5],
    [2, 3, 5, 5],
    [0, 5, 4, 6],
    [6, 5, 7, 6],
    [2, 6, 4, 8],
    [6, 6, 9, 7],
    [7, 7, 9, 8],
    [7, 8, 8, 12],
    [1, 8, 4, 9],
    [6, 12, 8, 13],
];

/// The darker stubble fields.
const STUBBLE: [Plot; 3] = [[2, 2, 5, 3], [9, 2, 10, 5], [12, 6, 13, 7]];

/// Adds the patchwork and, in the one cell the plots leave out, the farmstead.
///
/// The plots never overlap, so each gets a canvas of its own: one shared canvas would cut
/// every earlier plot along each later plot's edges.
fn farmland(bounds: Box3, m: &mut Model) {
    let share = |u: u8| f32::from(u) / 14.0;
    for (plots, colour) in [
        (&PASTURE[..], swatch::FOLIAGE_DARK),
        (&WHEAT[..], swatch::GOLD),
        (&STUBBLE[..], swatch::OCHRE),
    ] {
        for &[left, top, right, bottom] in plots {
            let mut c = Canvas::blank(bounds);
            c.paint_rect(
                at(bounds, share(left), share(top)),
                at(bounds, share(right), share(bottom)),
                colour,
            );
            m.push(c.into_model());
        }
    }
    // The farm's cell: the yard with its lane, then roofs (barn, house and two sheds).
    let mut c = Canvas::blank(bounds);
    for (left, top, right, bottom, colour) in [
        (share(8), share(5), share(9), share(6), swatch::FOLIAGE_DARK),
        (
            0.577,
            0.362,
            0.637,
            0.424,
            swatch::FOLIAGE_DARK.darker(0.25),
        ),
        (0.580, 0.390, 0.634, 0.401, swatch::DIRT),
        (0.582, 0.368, 0.608, 0.386, swatch::DARK_RED),
        (0.615, 0.370, 0.631, 0.386, swatch::WHITE),
        (0.581, 0.406, 0.597, 0.418, swatch::GREY),
        (0.615, 0.406, 0.631, 0.416, swatch::GREY),
    ] {
        c.paint_rect(at(bounds, left, top), at(bounds, right, bottom), colour);
    }
    m.push(c.into_model());
}

/// The legacy flat tiles' plain grey, which no swatch matches: the road loop and the airfield
/// ends take it.
const LEGACY_ROAD: Colour = Colour::rgb(92, 102, 115);

/// Paints the road loop, open at `+x`, over the shares `v` of `bounds`' z side.
///
/// Its roads are a twelfth of that span wide, the pair of lanes leaving at `-x` half that.
fn road_loop(c: &mut Canvas, bounds: Box3, v: (f32, f32)) {
    const ROAD: f32 = 1.0 / 12.0;
    const BEND: f32 = 2.0 * ROAD;
    // The cross road's sides and where the bends begin, as shares of the x side.
    const CROSS: (f32, f32) = (0.375, 0.4375);
    const BEND_U: f32 = 0.5;
    let p = |u: f32, w: f32| at(bounds, u, v.0 + (v.1 - v.0) * w);
    for flip in [false, true] {
        let q = |u: f32, w: f32| p(u, if flip { 1.0 - w } else { w });
        c.paint_rect(q(BEND_U, 0.0), q(1.0, ROAD), LEGACY_ROAD);
        c.paint_convex(
            &[
                q(BEND_U, 0.0),
                q(BEND_U, ROAD),
                q(CROSS.1, BEND),
                q(CROSS.0, BEND),
            ],
            LEGACY_ROAD,
        );
        c.paint_rect(
            q(0.0, 0.5 - 0.75 * ROAD),
            q(CROSS.0, 0.5 - 0.25 * ROAD),
            LEGACY_ROAD,
        );
    }
    c.paint_rect(p(CROSS.0, BEND), p(CROSS.1, 1.0 - BEND), LEGACY_ROAD);
}

/// Paints the ends of the airfields either side of the loop: two runways and their taxiways at
/// the low z end, one runway and its two at the high end, joined at `-x`.
fn airfield_ends(c: &mut Canvas, bounds: Box3) {
    // `[left, top, right, bottom]` in 48ths of the box; the z spans are the ones the
    // neighbouring stand-in 0x04CB draws, so the strips meet; the joins and crossed taxiways
    // follow our 0x04C6 and 0x04CE rows.
    const STRIPS: [[f32; 4]; 10] = [
        [0.0, 0.0, 48.0, 1.0],
        [0.0, 2.0, 48.0, 4.0],
        [0.0, 6.0, 48.0, 9.0],
        [0.0, 10.0, 48.0, 11.0],
        [0.0, 4.0, 3.0, 6.0],
        [0.0, 40.0, 48.0, 41.0],
        [0.0, 43.0, 48.0, 45.0],
        [0.0, 47.0, 48.0, 48.0],
        [0.0, 41.0, 4.0, 43.0],
        [0.0, 45.0, 4.0, 47.0],
    ];
    let p = |u: f32, v: f32| at(bounds, u / 48.0, v / 48.0);
    for [left, top, right, bottom] in STRIPS {
        c.paint_rect(p(left, top), p(right, bottom), LEGACY_ROAD);
    }
    // The crossed taxiways between the two runways.
    for (a, b) in [(4.0, 6.0), (6.0, 4.0)] {
        c.paint_convex(
            &[p(9.0, a), p(11.0, a), p(18.0, b), p(16.0, b)],
            LEGACY_ROAD,
        );
    }
}

/// The XZ point at box share `(u, v)` of `bounds`.
fn at(bounds: Box3, u: f32, v: f32) -> [f32; 2] {
    let [sx, _, sz] = bounds.size();
    [(u - 0.5) * sx, (v - 0.5) * sz]
}

/// A regular octagon centred on `centre` with circumradius `radius`, in metres.
fn octagon(centre: [f32; 2], radius: f32) -> [[f32; 2]; 8] {
    std::array::from_fn(|k| {
        let angle = std::f32::consts::TAU * k as f32 / 8.0;
        [
            centre[0] + radius * angle.cos(),
            centre[1] + radius * angle.sin(),
        ]
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{CheckOpts, RecipeCase, check_recipe};
    use stunt_core::world::OpenModelMesh;

    /// One prop row's test data: kind, id, real `shapes.csv` box and `budget(tris, placed)`.
    const ROWS: [(Kind, u16, [f32; 3], u32); 16] = [
        (Kind::Threshold, 0x0227, [20.0, 0.0, 10.5], 200),
        (Kind::PondField, 0x02AA, [1056.0, 0.0, 1472.0], 250),
        (Kind::Farmland, 0x0371, [1536.0, 0.0, 1536.0], 570),
        (Kind::HighwayDiagonal, 0x0568, [18.0, 0.0, 12.0], 99),
        (Kind::HighwayDiagonal, 0x0569, [66.0, 0.0, 60.0], 200),
        (Kind::HighwayDiagonal, 0x056A, [245.91, 0.0, 240.0], 200),
        (Kind::CentreDashes, 0x05F6, [35.0, 0.0, 1.0], 200),
        (Kind::AirfieldLoop, 0x04CF, [128.0, 0.0, 384.0], 360),
        (Kind::RoadLoop, 0x04D2, [128.0, 0.0, 96.0], 200),
        (Kind::Bands, 0x051A, [16.0, 0.0, 22.0], 200),
        (Kind::Bands, 0x0526, [64.0, 0.0, 22.0], 200),
        (Kind::Roundabout, 0x0543, [32.0, 0.0, 18.0], 200),
        (Kind::Road, 0x0572, [4.0, 0.0, 4.0], 60),
        (Kind::Patch, 0x03BE, [256.0, 0.0, 256.0], 200),
        (Kind::Pool, 0x0537, [44.0, 0.0, 13.44], 200),
        (Kind::Mat, 0x3F05, [0.82, 0.02, 1.02], 200),
    ];

    fn of(kind: Kind) -> Params {
        Params {
            kind,
            road: Vec::new(),
            features: Vec::new(),
            bands: Vec::new(),
            base: None,
            jag: None,
            inside: None,
            dash_count: None,
            link: Vec::new(),
            style: None,
            curve: None,
            layout: None,
            outline: None,
            ground: None,
            trim: None,
            scene: None,
            shape: None,
            furrows: false,
            plan: None,
            footprint: None,
            drawing: None,
        }
    }

    /// The band rows of 0x0526, as its `flat_tile.toml` row names them.
    fn band_rows() -> Vec<Band> {
        [
            "road@52-70+172-181",
            "road@74-92+155-164",
            "median@70-74^28",
            "verge@48-52+181-181",
            "verge@92-96+155-155",
        ]
        .iter()
        .map(|&b| Band::try_from(b.to_owned()).expect("a valid band"))
        .collect()
    }

    /// The band rows of 0x051A, as its `flat_tile.toml` row names them.
    fn highway_band_rows() -> Vec<Band> {
        [
            "verge@190-196+138-140",
            "road@4-22+122-138/dashed",
            "median@22-26+118-122",
            "road@26-44+102-118/dashed",
            "verge@44-50+100-102",
        ]
        .iter()
        .map(|&b| Band::try_from(b.to_owned()).expect("a valid band"))
        .collect()
    }

    fn coast_rows() -> Vec<Band> {
        ["field@180-216+24-60", "sand@60-84+168-180"]
            .iter()
            .map(|&b| Band::try_from(b.to_owned()).expect("a valid band"))
            .collect()
    }

    /// The plain parameters of `id`'s `ROWS` row, where a kind has more than one row.
    fn params_for_id(id: u16) -> Params {
        match id {
            0x051A => Params {
                kind: Kind::Bands,
                bands: highway_band_rows(),
                ..of(Kind::Bands)
            },
            _ => params_for(Kind::Bands),
        }
    }

    /// The plain parameters of `kind`'s `ROWS` row: the road row is 0x0572's dashes road.
    fn params_for(kind: Kind) -> Params {
        match kind {
            Kind::Bands => Params {
                bands: band_rows(),
                ..of(kind)
            },
            Kind::Roundabout => Params {
                features: vec![Feature::Lines],
                ..of(kind)
            },
            Kind::Road => road_with(&["w0-48", "e0-48"], &[Feature::Straight, Feature::Dashes]),
            Kind::Patch => Params {
                ground: Some(BandColour::Scrub),
                outline: Some(Outline::Thicket),
                ..of(kind)
            },
            Kind::Pool => Params {
                ground: Some(BandColour::Sea),
                outline: Some(Outline::Reach),
                ..of(kind)
            },
            Kind::Mat => Params {
                ground: Some(BandColour::Towel),
                trim: Some(BandColour::Rust),
                ..of(kind)
            },
            _ => of(kind),
        }
    }

    fn road_with(ends: &[&str], features: &[Feature]) -> Params {
        Params {
            road: ends
                .iter()
                .map(|&e| End::try_from(e.to_owned()).expect("a valid end"))
                .collect(),
            features: features.to_vec(),
            ..of(Kind::Road)
        }
    }

    fn road(ends: &[&str]) -> Params {
        road_with(ends, &[])
    }

    /// The parameters of the `ROWS` row `id` of `kind`.
    fn row_params(kind: Kind, id: u16) -> Params {
        if kind == Kind::Bands {
            params_for_id(id)
        } else {
            params_for(kind)
        }
    }

    /// The mesh of `kind` in `size` at `seed` with `budget`.
    fn mesh(kind: Kind, size: [f32; 3], seed: u32, budget: u32) -> OpenModelMesh {
        mesh_with(&params_for(kind), size, seed, budget)
    }

    /// The mesh of `params` in `size` at `seed` with `budget`.
    fn mesh_with(params: &Params, size: [f32; 3], seed: u32, budget: u32) -> OpenModelMesh {
        let site = Site { size, seed, budget };
        let mut m = Model::new();
        FlatTile::build(params, &site, &mut m);
        m.finish_with(size, FlatTile::FIT)
    }

    /// The box shares `(u, v)` of vertex `p` in `size`.
    fn share(p: [f32; 3], size: [f32; 3]) -> (f32, f32) {
        (p[0] / size[0] + 0.5, p[2] / size[2] + 0.5)
    }

    /// The cross product of `a -> b` and `a -> c` in XZ.
    fn xz_cross(a: [f32; 2], b: [f32; 2], c: [f32; 2]) -> f32 {
        (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
    }

    /// The solid colour covering `p` in `mesh`.
    fn colour_at(mesh: &OpenModelMesh, p: [f32; 2]) -> [u8; 3] {
        let mut found = None;
        for (index, (tri, _)) in mesh.triangles.iter().enumerate() {
            let q = tri.map(|v| [v[0], v[2]]);
            let area = xz_cross(q[0], q[1], q[2]);
            if area.abs() <= 1e-12 {
                continue;
            }
            let sign = if area > 0.0 { 1.0 } else { -1.0 };
            let inside = sign * xz_cross(q[0], q[1], p) >= -1e-4
                && sign * xz_cross(q[1], q[2], p) >= -1e-4
                && sign * xz_cross(q[2], q[0], p) >= -1e-4;
            if !inside {
                continue;
            }
            let colours = mesh
                .corner_colours
                .get(index)
                .expect("corner colours are aligned with triangles");
            assert!(
                colours.iter().all(|colour| *colour == colours[0]),
                "triangle {index} has one flat colour"
            );
            // The last covering triangle wins, as a later decal draws over its ground.
            found = Some(colours[0]);
        }
        found.unwrap_or_else(|| panic!("no triangle covers {p:?}"))
    }

    /// The `field`, `slab` and `scene` kinds keep the recipe's rules, the rail bed at the lean
    /// budget `0x06CE` may spend.
    #[test]
    fn fields_slabs_and_scenes_fill_their_boxes() {
        let ground = |kind, colour| Params {
            ground: Some(colour),
            ..of(kind)
        };
        let scene = |scene| Params {
            scene: Some(scene),
            ..of(Kind::Scene)
        };
        let cases = [
            RecipeCase {
                label: "field",
                params: Params {
                    furrows: true,
                    ..ground(Kind::Field, BandColour::Sand)
                },
                toml: r#"{ kind = "field", ground = "sand", furrows = true }"#,
                flat: true,
            },
            RecipeCase {
                label: "slab",
                params: ground(Kind::Slab, BandColour::Road),
                toml: r#"{ kind = "slab", ground = "road" }"#,
                flat: true,
            },
            RecipeCase {
                label: "rail-bed",
                params: scene(Scene::RailBed),
                toml: r#"{ kind = "scene", scene = "rail_bed" }"#,
                flat: true,
            },
            RecipeCase {
                label: "tee",
                params: scene(Scene::Tee),
                toml: r#"{ kind = "scene", scene = "tee" }"#,
                flat: false,
            },
        ];
        check_recipe::<FlatTile>(
            &cases,
            // `0x06CE`'s (tris, placed), then an ordinary row's.
            &[(12, 833), (20, 1)],
            CheckOpts {
                fit: FitMode::Exact,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn flat_tile_fills_its_box_within_its_budget() {
        let cases = [
            RecipeCase {
                label: "farmland",
                params: of(Kind::Farmland),
                toml: r#"{ kind = "farmland" }"#,
                flat: true,
            },
            RecipeCase {
                label: "pond-field",
                params: of(Kind::PondField),
                toml: r#"{ kind = "pond_field" }"#,
                flat: true,
            },
            RecipeCase {
                label: "threshold",
                params: of(Kind::Threshold),
                toml: r#"{ kind = "threshold" }"#,
                flat: true,
            },
            RecipeCase {
                label: "highway-diagonal",
                params: of(Kind::HighwayDiagonal),
                toml: r#"{ kind = "highway_diagonal" }"#,
                flat: true,
            },
            RecipeCase {
                label: "centre-dashes",
                params: of(Kind::CentreDashes),
                toml: r#"{ kind = "centre_dashes" }"#,
                flat: true,
            },
            RecipeCase {
                label: "airfield-loop",
                params: of(Kind::AirfieldLoop),
                toml: r#"{ kind = "airfield_loop" }"#,
                flat: true,
            },
            RecipeCase {
                label: "road-loop",
                params: of(Kind::RoadLoop),
                toml: r#"{ kind = "road_loop" }"#,
                flat: true,
            },
            RecipeCase {
                label: "road",
                params: road(&["w5 s16", "e38 32,43", "n8-24"]),
                toml: r#"{ kind = "road", road = ["w5 s16", "e38 32,43", "n8-24"] }"#,
                flat: true,
            },
            RecipeCase {
                label: "straight-road",
                params: road_with(&["w0-12", "e28 42,36", "n24-36"], &[Feature::Straight]),
                toml: r#"{ kind = "road", road = ["w0-12", "e28 42,36", "n24-36"], features = ["straight"] }"#,
                flat: true,
            },
            RecipeCase {
                label: "slant-road",
                params: road_with(&["e32-48", "w0-24"], &[Feature::Slant]),
                toml: r#"{ kind = "road", road = ["e32-48", "w0-24"], features = ["slant"] }"#,
                flat: true,
            },
            RecipeCase {
                label: "bands",
                params: Params {
                    bands: band_rows(),
                    ..of(Kind::Bands)
                },
                toml: r#"{ kind = "bands", bands = ["road@52-70+172-181", "road@74-92+155-164", "median@70-74^28", "verge@48-52+181-181", "verge@92-96+155-155"] }"#,
                flat: true,
            },
            RecipeCase {
                label: "inside-bands",
                params: Params {
                    bands: vec![Band::try_from("khaki@36-192".to_owned()).expect("a valid band")],
                    inside: Some(Inside::BottomNotch),
                    ..of(Kind::Bands)
                },
                toml: r#"{ kind = "bands", bands = ["khaki@36-192"], inside = "bottom_notch" }"#,
                flat: true,
            },
            RecipeCase {
                label: "highway-bands",
                params: Params {
                    bands: highway_band_rows(),
                    ..of(Kind::Bands)
                },
                toml: r#"{ kind = "bands", bands = ["verge@190-196+138-140", "road@4-22+122-138/dashed", "median@22-26+118-122", "road@26-44+102-118/dashed", "verge@44-50+100-102"] }"#,
                flat: true,
            },
            RecipeCase {
                label: "roundabout-lines",
                params: Params {
                    features: vec![Feature::Lines],
                    ..of(Kind::Roundabout)
                },
                toml: r#"{ kind = "roundabout", features = ["lines"] }"#,
                flat: true,
            },
            RecipeCase {
                label: "jagged-coast",
                params: Params {
                    base: Some(BandColour::Water),
                    jag: Some(62),
                    bands: coast_rows(),
                    ..of(Kind::Bands)
                },
                toml: r#"{ kind = "bands", base = "water", bands = ["field@180-216+24-60", "sand@60-84+168-180"], jag = 62 }"#,
                flat: true,
            },
            RecipeCase {
                label: "link",
                params: Params {
                    link: ["132-168", "24-60"]
                        .map(|m| Mouth::try_from(m.to_owned()).expect("a mouth"))
                        .to_vec(),
                    style: Some(Style::Centre),
                    ..of(Kind::Link)
                },
                toml: r#"{ kind = "link", link = ["132-168", "24-60"], style = "centre" }"#,
                flat: true,
            },
            RecipeCase {
                label: "curve",
                params: Params {
                    curve: Some(Curve::TopToCorner),
                    features: vec![Feature::Lines, Feature::Mirror],
                    ..of(Kind::Curve)
                },
                toml: r#"{ kind = "curve", curve = "top_to_corner", features = ["lines", "mirror"] }"#,
                flat: true,
            },
            RecipeCase {
                label: "patches",
                params: Params {
                    layout: Some(Layout::EarthRight),
                    ..of(Kind::Patches)
                },
                toml: r#"{ kind = "patches", layout = "earth_right" }"#,
                flat: true,
            },
            RecipeCase {
                label: "concrete-bays",
                params: Params {
                    drawing: Some(Drawing::ConcreteBays),
                    ..of(Kind::Drawn)
                },
                toml: r#"{ kind = "drawn", drawing = "concrete_bays" }"#,
                flat: true,
            },
            RecipeCase {
                label: "cut-junction",
                params: Params {
                    drawing: Some(Drawing::CutJunction),
                    ..of(Kind::Drawn)
                },
                toml: r#"{ kind = "drawn", drawing = "cut_junction" }"#,
                flat: true,
            },
            RecipeCase {
                label: "cut-hexagon",
                params: Params {
                    drawing: Some(Drawing::CutHexagon),
                    ..of(Kind::Drawn)
                },
                toml: r#"{ kind = "drawn", drawing = "cut_hexagon" }"#,
                flat: true,
            },
            RecipeCase {
                label: "grey-field-loop",
                params: Params {
                    drawing: Some(Drawing::GreyFieldLoop),
                    ..of(Kind::Drawn)
                },
                toml: r#"{ kind = "drawn", drawing = "grey_field_loop" }"#,
                flat: true,
            },
            RecipeCase {
                label: "grey-field-mirror",
                params: Params {
                    drawing: Some(Drawing::GreyFieldMirror),
                    ..of(Kind::Drawn)
                },
                toml: r#"{ kind = "drawn", drawing = "grey_field_mirror" }"#,
                flat: true,
            },
            RecipeCase {
                label: "paired-bands",
                params: Params {
                    drawing: Some(Drawing::PairedBands),
                    ..of(Kind::Drawn)
                },
                toml: r#"{ kind = "drawn", drawing = "paired_bands" }"#,
                flat: true,
            },
            RecipeCase {
                label: "paired-bands-turned",
                params: Params {
                    drawing: Some(Drawing::PairedBandsTurned),
                    ..of(Kind::Drawn)
                },
                toml: r#"{ kind = "drawn", drawing = "paired_bands_turned" }"#,
                flat: true,
            },
            RecipeCase {
                label: "concrete-yard",
                params: Params {
                    drawing: Some(Drawing::ConcreteYard),
                    ..of(Kind::Drawn)
                },
                toml: r#"{ kind = "drawn", drawing = "concrete_yard" }"#,
                flat: true,
            },
            RecipeCase {
                label: "park-paths",
                params: Params {
                    drawing: Some(Drawing::ParkPaths),
                    ..of(Kind::Drawn)
                },
                toml: r#"{ kind = "drawn", drawing = "park_paths" }"#,
                flat: true,
            },
            RecipeCase {
                label: "diamond-yard",
                params: Params {
                    drawing: Some(Drawing::DiamondYard),
                    ..of(Kind::Drawn)
                },
                toml: r#"{ kind = "drawn", drawing = "diamond_yard" }"#,
                flat: true,
            },
            RecipeCase {
                label: "pool-yard",
                params: Params {
                    drawing: Some(Drawing::PoolYard),
                    ..of(Kind::Drawn)
                },
                toml: r#"{ kind = "drawn", drawing = "pool_yard" }"#,
                flat: true,
            },
            RecipeCase {
                label: "pond-yard",
                params: Params {
                    drawing: Some(Drawing::PondYard),
                    ..of(Kind::Drawn)
                },
                toml: r#"{ kind = "drawn", drawing = "pond_yard" }"#,
                flat: true,
            },
            RecipeCase {
                label: "pool-pond-yard",
                params: Params {
                    drawing: Some(Drawing::PoolPondYard),
                    ..of(Kind::Drawn)
                },
                toml: r#"{ kind = "drawn", drawing = "pool_pond_yard" }"#,
                flat: true,
            },
            RecipeCase {
                label: "loop-tail",
                params: Params {
                    drawing: Some(Drawing::LoopTail),
                    ..of(Kind::Drawn)
                },
                toml: r#"{ kind = "drawn", drawing = "loop_tail" }"#,
                flat: true,
            },
            RecipeCase {
                label: "marked-concrete",
                params: Params {
                    drawing: Some(Drawing::MarkedConcrete),
                    ..of(Kind::Drawn)
                },
                toml: r#"{ kind = "drawn", drawing = "marked_concrete" }"#,
                flat: true,
            },
            RecipeCase {
                label: "grey-slant",
                params: Params {
                    drawing: Some(Drawing::GreySlant),
                    ..of(Kind::Drawn)
                },
                toml: r#"{ kind = "drawn", drawing = "grey_slant" }"#,
                flat: true,
            },
            RecipeCase {
                label: "apron-octagons",
                params: Params {
                    drawing: Some(Drawing::ApronOctagons),
                    ..of(Kind::Drawn)
                },
                toml: r#"{ kind = "drawn", drawing = "apron_octagons" }"#,
                flat: true,
            },
            RecipeCase {
                label: "far-town-grid",
                params: Params {
                    drawing: Some(Drawing::FarTownGrid),
                    ..of(Kind::Drawn)
                },
                toml: r#"{ kind = "drawn", drawing = "far_town_grid" }"#,
                flat: true,
            },
            RecipeCase {
                label: "l-shaped-roofs",
                params: Params {
                    footprint: Some(Footprint::LShapedRoofs),
                    ..of(Kind::Footprint)
                },
                toml: r#"{ kind = "footprint", footprint = "l_shaped_roofs" }"#,
                flat: true,
            },
            RecipeCase {
                label: "l-wide-roofs",
                params: Params {
                    footprint: Some(Footprint::LWideRoofs),
                    ..of(Kind::Footprint)
                },
                toml: r#"{ kind = "footprint", footprint = "l_wide_roofs" }"#,
                flat: true,
            },
            RecipeCase {
                label: "stepped-roofs",
                params: Params {
                    footprint: Some(Footprint::SteppedRoofs),
                    ..of(Kind::Footprint)
                },
                toml: r#"{ kind = "footprint", footprint = "stepped_roofs" }"#,
                flat: true,
            },
            RecipeCase {
                label: "slant-roof-lawn",
                params: Params {
                    footprint: Some(Footprint::SlantRoofLawn),
                    ..of(Kind::Footprint)
                },
                toml: r#"{ kind = "footprint", footprint = "slant_roof_lawn" }"#,
                flat: true,
            },
            RecipeCase {
                label: "notch-pool-lawn",
                params: Params {
                    footprint: Some(Footprint::NotchPoolLawn),
                    ..of(Kind::Footprint)
                },
                toml: r#"{ kind = "footprint", footprint = "notch_pool_lawn" }"#,
                flat: true,
            },
            RecipeCase {
                label: "step-down-roofs",
                params: Params {
                    footprint: Some(Footprint::StepDownRoofs),
                    ..of(Kind::Footprint)
                },
                toml: r#"{ kind = "footprint", footprint = "step_down_roofs" }"#,
                flat: true,
            },
            RecipeCase {
                label: "park-pond",
                params: Params {
                    footprint: Some(Footprint::ParkPond),
                    ..of(Kind::Footprint)
                },
                toml: r#"{ kind = "footprint", footprint = "park_pond" }"#,
                flat: true,
            },
            RecipeCase {
                label: "plant-yards",
                params: Params {
                    footprint: Some(Footprint::PlantYards),
                    ..of(Kind::Footprint)
                },
                toml: r#"{ kind = "footprint", footprint = "plant_yards" }"#,
                flat: true,
            },
            RecipeCase {
                label: "dock-basin",
                params: Params {
                    footprint: Some(Footprint::DockBasin),
                    ..of(Kind::Footprint)
                },
                toml: r#"{ kind = "footprint", footprint = "dock_basin" }"#,
                flat: true,
            },
            RecipeCase {
                label: "stadium-field",
                params: Params {
                    footprint: Some(Footprint::StadiumField),
                    ..of(Kind::Footprint)
                },
                toml: r#"{ kind = "footprint", footprint = "stadium_field" }"#,
                flat: true,
            },
            RecipeCase {
                label: "rail-bed",
                params: Params {
                    drawing: Some(Drawing::RailBed),
                    ..of(Kind::Drawn)
                },
                toml: r#"{ kind = "drawn", drawing = "rail_bed" }"#,
                flat: true,
            },
            RecipeCase {
                label: "town-grid",
                params: Params {
                    drawing: Some(Drawing::TownGrid),
                    ..of(Kind::Drawn)
                },
                toml: r#"{ kind = "drawn", drawing = "town_grid" }"#,
                flat: true,
            },
            RecipeCase {
                label: "pool-steps",
                params: Params {
                    footprint: Some(Footprint::PoolSteps),
                    ..of(Kind::Footprint)
                },
                toml: r#"{ kind = "footprint", footprint = "pool_steps" }"#,
                flat: true,
            },
        ];
        check_recipe::<FlatTile>(
            &cases,
            &[(57, 0), (25, 1), (8, 1), (4, 7)],
            CheckOpts {
                fit: FitMode::Exact,
                closed_solids: false,
                allow_empty: false,
            },
        );
        // The rail beds and the diagonal highway are placed thousands of times and are lean.
        let lean = [
            RecipeCase {
                label: "lean-rail-bed",
                params: Params {
                    drawing: Some(Drawing::RailBed),
                    ..of(Kind::Drawn)
                },
                toml: r#"{ kind = "drawn", drawing = "rail_bed" }"#,
                flat: true,
            },
            RecipeCase {
                label: "lean-highway-diagonal",
                params: of(Kind::HighwayDiagonal),
                toml: r#"{ kind = "highway_diagonal" }"#,
                flat: true,
            },
        ];
        check_recipe::<FlatTile>(
            &lean,
            &[(38, 3312), (14, 2989)],
            CheckOpts {
                fit: FitMode::Exact,
                closed_solids: false,
                allow_empty: false,
            },
        );
        // The ordinary road square is lean: its own triangle count and placements.
        let lean = [RecipeCase {
            label: "dashes-road",
            params: road_with(&["w0-48", "e0-48"], &[Feature::Straight, Feature::Dashes]),
            toml: r#"{ kind = "road", road = ["w0-48", "e0-48"], features = ["straight", "dashes"] }"#,
            flat: true,
        }];
        check_recipe::<FlatTile>(
            &lean,
            &[(14, 13948)],
            CheckOpts {
                fit: FitMode::Exact,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn plan_concrete_and_paving_are_marked_as_tarmac() {
        for params in [
            Params {
                drawing: Some(Drawing::ConcreteBays),
                ..of(Kind::Drawn)
            },
            Params {
                footprint: Some(Footprint::LShapedRoofs),
                ..of(Kind::Footprint)
            },
        ] {
            let mesh = mesh_with(&params, [32.0, 0.0, 32.0], 0, 200);
            let marked = (0..mesh.triangles.len()).any(|i| {
                let slot = usize::from(mesh.material_slot(i));
                mesh.materials.slots().nth(slot).map(|m| m.ground) == Some(GroundKind::Tarmac)
            });
            assert!(marked, "{:?} {:?}", params.drawing, params.footprint);
            if params.footprint.is_some() {
                // A rooftop unit is roof, so it is not paving.
                let unit = mesh.corner_colours.iter().enumerate().any(|(i, corners)| {
                    let slot = usize::from(mesh.material_slot(i));
                    let ground = mesh.materials.slots().nth(slot).map(|m| m.ground);
                    corners.iter().all(|c| *c == footprints::ROOF_UNIT.0)
                        && ground != Some(GroundKind::Tarmac)
                });
                assert!(unit, "no unpaved rooftop unit");
            }
        }
    }

    #[test]
    fn every_kind_fits_the_floor_budget() {
        for &(kind, id, size, budget) in &ROWS {
            let mesh = mesh_with(&row_params(kind, id), size, 0, budget);
            let tris = u32::try_from(mesh.triangles.len()).expect("triangle count fits u32");
            assert!(
                tris <= FlatTile::FLOOR,
                "{kind:?} draws {tris} triangles over the floor {}",
                FlatTile::FLOOR
            );
            assert!(
                tris <= budget,
                "{kind:?} draws {tris} triangles over {budget}"
            );
        }
    }

    #[test]
    fn tiles_lie_on_the_ground() {
        for &(kind, id, size, budget) in &ROWS {
            let mesh = mesh_with(&row_params(kind, id), size, u32::from(id), budget);
            assert!(
                mesh.lamps.is_empty(),
                "{kind:?} has no lamps, got {:?}",
                mesh.lamps
            );
            let [hx, _, hz] = [size[0] / 2.0, 0.0, size[2] / 2.0];
            for (tri, _) in &mesh.triangles {
                for p in tri {
                    assert_eq!(p[1], 0.0, "{kind:?} vertex {p:?} is off y = 0");
                    assert!(
                        p[0].abs() <= hx + 1e-3,
                        "{kind:?} vertex x {} outside ±{hx}",
                        p[0]
                    );
                    assert!(
                        p[2].abs() <= hz + 1e-3,
                        "{kind:?} vertex z {} outside ±{hz}",
                        p[2]
                    );
                }
            }
        }
    }

    #[test]
    fn pond_field_keeps_its_side_touches() {
        const EDGE: f32 = 1e-4;
        let &(_, id, size, budget) = ROWS
            .iter()
            .find(|&&(kind, ..)| kind == Kind::PondField)
            .expect("pond field row");
        let mesh = mesh(Kind::PondField, size, u32::from(id), budget);
        let mut corner = false;
        let mut right = Vec::new();
        let mut top = Vec::new();
        for (tri, _) in &mesh.triangles {
            for p in tri {
                let (u, v) = share(*p, size);
                let on_u_edge = u.abs() <= EDGE || (u - 1.0).abs() <= EDGE;
                let on_v_edge = v.abs() <= EDGE || (v - 1.0).abs() <= EDGE;
                if !(on_u_edge || on_v_edge) {
                    continue;
                }
                if u.abs() <= EDGE && (v - 1.0).abs() <= EDGE {
                    corner = true;
                } else if (u - 1.0).abs() <= EDGE && (0.21 - EDGE..=0.31 + EDGE).contains(&v) {
                    right.push(v);
                } else if v.abs() <= EDGE && (u - 0.62).abs() <= 0.02 + EDGE {
                    top.push(u);
                } else {
                    panic!("unexpected edge vertex ({u}, {v}) from {p:?}");
                }
            }
        }
        assert!(corner, "the tile keeps its (0, 1) corner");
        assert!(
            right.iter().any(|v| (v - 0.21).abs() <= EDGE)
                && right.iter().any(|v| (v - 0.31).abs() <= EDGE),
            "vertices on u = 1 lie between v = 0.21 and v = 0.31: {right:?}"
        );
        assert!(!top.is_empty(), "a vertex on v = 0 lies at u = 0.62 ± 0.02");
    }

    #[test]
    fn markings_reach_their_edges() {
        const EDGE: f32 = 1e-4;
        for &(kind, id, size, budget) in &ROWS {
            // The pond field touches only the sides its neighbours rely on.
            if kind == Kind::PondField {
                continue;
            }
            let mesh = mesh_with(&row_params(kind, id), size, u32::from(id), budget);
            let mut edges = [false; 4];
            for (tri, _) in &mesh.triangles {
                for p in tri {
                    let (u, v) = share(*p, size);
                    edges[0] |= (u - 0.0).abs() <= EDGE;
                    edges[1] |= (u - 1.0).abs() <= EDGE;
                    edges[2] |= (v - 0.0).abs() <= EDGE;
                    edges[3] |= (v - 1.0).abs() <= EDGE;
                }
            }
            assert_eq!(
                edges, [true; 4],
                "{kind:?} reaches the u = 0, u = 1, v = 0 and v = 1 edges"
            );
        }
    }

    /// Whether any triangle of `mesh` covers `p`.
    fn covered(mesh: &OpenModelMesh, p: [f32; 2]) -> bool {
        mesh.triangles.iter().any(|(tri, _)| {
            let [a, b, c] = tri.map(|v| [v[0], v[2]]);
            let sides = [xz_cross(a, b, p), xz_cross(b, c, p), xz_cross(c, a, p)];
            sides.iter().all(|&s| s >= 0.0) || sides.iter().all(|&s| s <= 0.0)
        })
    }

    #[test]
    fn the_road_loop_joins_up_in_both_stand_ins() {
        // Paved, then bare, box shares of the loop itself.
        let paved = [
            (1.0, 0.04),
            (0.5, 0.04),
            (0.45, 0.12),
            (0.41, 0.17),
            (0.41, 0.5),
            (0.41, 0.83),
            (0.45, 0.88),
            (1.0, 0.96),
            (0.0, 0.46),
            (0.37, 0.46),
            (0.0, 0.54),
            (0.37, 0.54),
        ];
        let bare = [
            (0.7, 0.5),
            (0.2, 0.5),
            (0.2, 0.2),
            (0.38, 0.03),
            (0.38, 0.97),
        ];
        for (kind, from, to) in [
            (Kind::RoadLoop, 0.0, 1.0),
            (Kind::AirfieldLoop, 0.375, 0.625),
        ] {
            let &(_, id, size, budget) = ROWS.iter().find(|row| row.0 == kind).expect("a row");
            let bounds = Box3::from_size(size).expect("a box");
            let mesh = mesh(kind, size, u32::from(id), budget);
            let point = |(u, w): (f32, f32)| at(bounds, u, from + (to - from) * w);
            for share in paved {
                assert!(
                    covered(&mesh, point(share)),
                    "{kind:?} leaves {share:?} bare"
                );
            }
            for share in bare {
                assert!(!covered(&mesh, point(share)), "{kind:?} paves {share:?}");
            }
        }
    }

    /// The diagonal highway rows.
    fn highway_rows() -> impl Iterator<Item = (u16, [f32; 3], u32)> {
        ROWS.iter()
            .filter(|&&(kind, ..)| kind == Kind::HighwayDiagonal)
            .map(|&(_, id, size, budget)| (id, size, budget))
    }

    #[test]
    fn the_highway_runs_from_minus_minus_to_plus_plus() {
        for (id, size, budget) in highway_rows() {
            let mesh = mesh(Kind::HighwayDiagonal, size, u32::from(id), budget);
            // Inside the corner by twice as far in `x` as in `z`, clear of the slanting side.
            let [hx, hz] = [size[0] / 2.0 - 0.2, size[2] / 2.0 - 0.1];
            assert!(covered(&mesh, [-hx, -hz]), "{id:#06X} starts at -x, -z");
            assert!(covered(&mesh, [hx, hz]), "{id:#06X} ends at +x, +z");
            assert!(!covered(&mesh, [hx, -hz]), "{id:#06X} is bare at +x, -z");
            assert!(!covered(&mesh, [-hx, hz]), "{id:#06X} is bare at -x, +z");
        }
    }

    #[test]
    fn highway_tiles_chain_along_the_diagonal() {
        const EDGE: f32 = 1e-3;
        for (id, size, budget) in highway_rows() {
            let mesh = mesh(Kind::HighwayDiagonal, size, u32::from(id), budget);
            // The `x` extent of the road's end on the `z` side at `z`.
            let end = |z: f32| {
                mesh.triangles
                    .iter()
                    .flat_map(|(tri, _)| tri)
                    .filter(|p| (p[2] - z).abs() <= EDGE)
                    .fold((f32::MAX, f32::MIN), |(low, high), p| {
                        (low.min(p[0]), high.max(p[0]))
                    })
            };
            // The next tile sits one box length along both `x` and `z`.
            let (near, far) = (end(-size[2] / 2.0), end(size[2] / 2.0));
            assert!(
                (near.0 + size[2] - far.0).abs() <= EDGE
                    && (near.1 + size[2] - far.1).abs() <= EDGE,
                "{id:#06X}: far end {far:?} is not the near end {near:?} moved by {}",
                size[2]
            );
        }
    }

    #[test]
    fn the_airfield_strips_meet_the_next_stand_in() {
        let &(kind, id, size, budget) = ROWS
            .iter()
            .find(|row| row.0 == Kind::AirfieldLoop)
            .expect("a row");
        let bounds = Box3::from_size(size).expect("a box");
        let mesh = mesh(kind, size, u32::from(id), budget);
        // 48ths of the z side paved where 0x04CB joins it, at `+x`.
        let paved = [0, 2, 3, 6, 7, 8, 10, 18, 29, 40, 43, 44, 47];
        for k in 0..48u8 {
            let p = at(bounds, 0.999, (f32::from(k) + 0.5) / 48.0);
            assert_eq!(covered(&mesh, p), paved.contains(&k), "48th {k}");
        }
    }

    #[test]
    fn the_pond_is_water_in_sand_in_grass() {
        let &(_, _, size, _) = ROWS
            .iter()
            .find(|&&(kind, ..)| kind == Kind::PondField)
            .expect("pond field row");
        let bounds = Box3::from_size(size).expect("pond field box");
        let s = size[0].min(size[2]);
        let centre = at(bounds, 0.42, 0.58);
        let mesh = mesh(Kind::PondField, size, 0x02AA, 250);
        assert_eq!(colour_at(&mesh, centre), swatch::WATER.0, "pond centre");
        assert_eq!(
            colour_at(&mesh, [centre[0] + 0.115 * s, centre[1]]),
            swatch::SAND.0,
            "sand ring"
        );
        assert_eq!(
            colour_at(&mesh, [centre[0] + 0.20 * s, centre[1]]),
            swatch::GRASS.0,
            "grass field"
        );
    }

    /// One `road` row's test data: id, ends, features and real `shapes.csv` box.
    type RoadRow = (u16, &'static [&'static str], &'static [Feature], [f32; 3]);

    /// The ends, features and box of the `road` rows and their far copies;
    /// 0x041F repeats 0x0420's, 0x041D repeats 0x041E's, 0x0421 repeats 0x0422's, 0x055B and
    /// 0x055C repeat 0x055A's, and 0x055D is 0x055A's ends with `plain`.
    const ROADS: [RoadRow; 13] = [
        (
            0x041E,
            &["e24-48", "w24 s5"],
            &[Feature::Straight],
            [18.0, 0.0, 8.0],
        ),
        (
            0x0420,
            &["n43 e32", "s10 5,16", "w24-40"],
            &[],
            [20.0, 0.0, 12.0],
        ),
        (
            0x0422,
            &["w0-12", "e28 42,36", "n24-36"],
            &[Feature::Straight, Feature::Flare],
            [16.0, 0.0, 24.0],
        ),
        (
            0x042E,
            &["w2 s3", "n43-48"],
            &[Feature::Straight, Feature::Plain],
            [31.0, 0.0, 32.0],
        ),
        (
            0x042F,
            &["n0-5", "e0-6"],
            &[Feature::Straight, Feature::Plain],
            [32.0, 0.0, 32.0],
        ),
        (
            0x0430,
            &["s0-4", "n9-15", "n20-26", "s44-48"],
            &[Feature::Straight, Feature::Plain],
            [33.0, 0.0, 16.0],
        ),
        (0x0439, &["s0-24", "n24 e43"], &[], [8.0, 0.0, 18.0]),
        (
            0x043A,
            &["w5 s16", "e38 32,43", "n8-24"],
            &[],
            [12.0, 0.0, 20.0],
        ),
        (
            0x043B,
            &["n36-48", "s20 12,6", "w12-24"],
            &[Feature::Straight, Feature::Flare],
            [24.0, 0.0, 16.0],
        ),
        (
            0x0459,
            &["s0-1", "n18-20", "s20-22", "n21-23", "s47-48", "n22-24"],
            &[Feature::Straight, Feature::Plain],
            [90.0, 0.0, 64.0],
        ),
        (
            0x045A,
            &["s0-1", "n18-20", "s20-22", "n21-23", "s47-48", "n22-24"],
            &[Feature::Straight, Feature::Plain],
            [90.0, 0.0, 64.0],
        ),
        (
            0x045B,
            &["s0-1", "n18-20", "s20-22", "n21-23", "s47-48", "n22-24"],
            &[Feature::Straight, Feature::Plain],
            [88.0, 0.0, 64.0],
        ),
        (
            0x055A,
            &["e32-48", "w0-24"],
            &[Feature::Slant],
            [16.0, 0.0, 12.0],
        ),
    ];

    #[test]
    fn roads_meet_their_ends_and_fit_the_floor_budget() {
        const EDGE: f32 = 0.015;
        for (id, ends, features, size) in ROADS {
            let params = road_with(ends, features);
            let site = Site {
                size,
                seed: u32::from(id),
                budget: FlatTile::FLOOR,
            };
            let mut m = Model::new();
            FlatTile::build(&params, &site, &mut m);
            let mesh = m.finish_with(size, FlatTile::FIT);
            let tris = mesh.triangles.len();
            assert!(tris <= 200, "0x{id:04X} draws {tris} triangles");
            let points: Vec<(f32, f32)> = mesh
                .triangles
                .iter()
                .flat_map(|(tri, _)| tri.map(|p| share(p, size)))
                .collect();
            let near = |a: f32, b: f32| (a - b).abs() <= EDGE;
            // Every end's points are reached.
            let ends: Vec<Vec<(f32, f32)>> = params
                .road
                .iter()
                .map(|end| {
                    end.cut(site.box3().expect("a box"))
                        .map(|p| (p[0] / size[0] + 0.5, p[1] / size[2] + 0.5))
                        .to_vec()
                })
                .collect();
            for &(u, v) in ends.iter().flatten() {
                assert!(
                    points.iter().any(|&(a, b)| near(a, u) && near(b, v)),
                    "0x{id:04X} misses its end point ({u}, {v})"
                );
            }
            // And the paving touches a side only within one end's cut.
            for &(u, v) in &points {
                let on = |a: f32| a.abs() <= 1e-3 || (a - 1.0).abs() <= 1e-3;
                let on_side = on(u) || on(v);
                let in_cut = ends.iter().any(|end| {
                    let span = |f: fn(&(f32, f32)) -> f32| {
                        let (a, b) = (f(&end[0]), f(&end[1]));
                        a.min(b) - EDGE..=a.max(b) + EDGE
                    };
                    span(|p| p.0).contains(&u) && span(|p| p.1).contains(&v)
                });
                // A slant road's +z edge runs level along the +z side for its first quarter.
                let slant_run = features.contains(&Feature::Slant)
                    && (v - 1.0).abs() <= 1e-3
                    && u >= 0.75 - EDGE;
                assert!(
                    !on_side || in_cut || slant_run,
                    "0x{id:04X} touches a side at ({u}, {v}) outside its ends"
                );
            }
        }
    }

    #[test]
    fn a_slant_row_is_drawn_level_for_its_first_quarter_plain_or_marked() {
        // A slant's edge holds the first cut's `z` until a quarter of the way across, which a
        // square-to-both-faces bend does not.
        let size = [16.0, 0.0, 12.0];
        for features in [&[Feature::Slant][..], &[Feature::Slant, Feature::Plain][..]] {
            let site = Site {
                size,
                seed: 0x055A,
                budget: FlatTile::FLOOR,
            };
            let mut m = Model::new();
            FlatTile::build(&road_with(&["e32-48", "w0-24"], features), &site, &mut m);
            let mesh = m.finish_with(size, FlatTile::FIT);
            let has = |u: f32, v: f32| {
                mesh.triangles.iter().any(|(tri, _)| {
                    tri.iter().any(|&p| {
                        let (a, b) = share(p, size);
                        (a - u).abs() < 1e-3 && (b - v).abs() < 1e-3
                    })
                })
            };
            assert!(has(0.75, 1.0), "{features:?}: outer edge leaves level");
            assert!(
                has(0.75, 32.0 / 48.0),
                "{features:?}: inner edge leaves level"
            );
        }
    }

    #[test]
    fn a_slant_bends_one_way_only() {
        let params = road_with(&["e32-48", "w0-24"], &[Feature::Slant]);
        let bounds = Box3::from_size([16.0, 0.0, 12.0]).expect("a box");
        let [a, b] = [params.road[0].cut(bounds), params.road[1].cut(bounds)];
        let sides = road::Sides::slant(a, b);
        for (name, edge) in [("left", &sides.left), ("right", &sides.right)] {
            let turns: Vec<f32> = edge
                .windows(3)
                .filter_map(|w| match *w {
                    [a, b, c] => Some(xz_cross(a, b, c)),
                    _ => None,
                })
                .filter(|&turn| turn.abs() > 1e-6)
                .collect();
            assert!(!turns.is_empty(), "slant {name} edge bends");
            assert!(
                turns.iter().all(|&turn| turn > 0.0) || turns.iter().all(|&turn| turn < 0.0),
                "slant {name} edge bends one way only, turns {turns:?}"
            );
        }
    }

    #[test]
    fn flares_pave_their_gore() {
        // The flare triangles in 48ths: 0x0421/0x0422 run (24, 297/7), (24, 180/7), (0, 12);
        // 0x043B runs (39/7, 24), (156/7, 24), (36, 48). Test each at its centroid.
        let mut rows: Vec<RoadRow> = ROADS
            .iter()
            .filter(|&&(_, _, features, _)| features.contains(&Feature::Flare))
            .copied()
            .collect();
        // 0x0421 repeats 0x0422's ends, features and box.
        rows.push((
            0x0421,
            &["w0-12", "e28 42,36", "n24-36"],
            &[Feature::Straight, Feature::Flare],
            [16.0, 0.0, 24.0],
        ));
        for (id, ends, features, size) in rows {
            let params = road_with(ends, features);
            let site = Site {
                size,
                seed: u32::from(id),
                budget: FlatTile::FLOOR,
            };
            let mut m = Model::new();
            FlatTile::build(&params, &site, &mut m);
            let mesh = m.finish_with(size, FlatTile::FIT);
            let bounds = site.box3().expect("a box");
            let (u, v) = match id {
                0x0421 | 0x0422 => (16.0 / 48.0, (187.0 / 7.0) / 48.0),
                0x043B => ((149.0 / 7.0) / 48.0, 32.0 / 48.0),
                _ => panic!("unexpected flare row 0x{id:04X}"),
            };
            assert_eq!(
                colour_at(&mesh, at(bounds, u, v)),
                swatch::ROAD.0,
                "0x{id:04X} flare gore"
            );
        }
    }

    #[test]
    fn check_counts_road_ends_by_straight() {
        let ends = ["w0-12", "e28 42,36", "n24-36", "s0-4", "n9-15", "w24 s5"];
        for n in [2, 3, 4, 6] {
            let params = road_with(&ends[..n], &[Feature::Straight]);
            assert!(FlatTile::check(&params).is_ok(), "straight with {n} ends");
        }
        for n in [0, 1, 5] {
            let params = road_with(&ends[..n], &[Feature::Straight]);
            assert!(FlatTile::check(&params).is_err(), "straight with {n} ends");
        }
        for n in [2, 3] {
            let params = road_with(&ends[..n], &[]);
            assert!(FlatTile::check(&params).is_ok(), "bent with {n} ends");
        }
        for n in [0, 1, 4, 5, 6] {
            let params = road_with(&ends[..n], &[]);
            assert!(FlatTile::check(&params).is_err(), "bent with {n} ends");
        }
        for features in [
            &[Feature::Flare][..],
            &[Feature::Straight, Feature::Flare][..],
        ] {
            let params = road_with(&ends[..3], features);
            assert!(FlatTile::check(&params).is_ok(), "flare with 3 ends");
            for n in [0, 1, 2, 4, 5, 6] {
                let params = road_with(&ends[..n], features);
                assert!(FlatTile::check(&params).is_err(), "flare with {n} ends");
            }
        }
        let slant = road_with(&["e32-48", "w0-24"], &[Feature::Slant]);
        assert!(
            FlatTile::check(&slant).is_ok(),
            "slant between opposite faces"
        );
        for (ends, features) in [
            (&["e32-48"][..], &[Feature::Slant][..]),
            (&["e32-48", "w0-24", "n0-12"][..], &[Feature::Slant][..]),
            (
                &["e32-48", "w0-24"][..],
                &[Feature::Slant, Feature::Straight][..],
            ),
            (
                &["e32-48", "w0-24", "n0-12"][..],
                &[Feature::Slant, Feature::Flare][..],
            ),
            (&["e32-48", "e0-12"][..], &[Feature::Slant][..]),
            (&["e32-48", "n0-12"][..], &[Feature::Slant][..]),
            (&["n43 e32", "s10 5,16"][..], &[Feature::Slant][..]),
        ] {
            let params = road_with(ends, features);
            assert!(
                FlatTile::check(&params).is_err(),
                "slant refuses {ends:?} {features:?}"
            );
        }
    }

    #[test]
    fn the_bands_meet_the_u_sides_at_the_spans_the_row_names() {
        const EDGE: f32 = 1e-4;
        let &(_, id, size, budget) = ROWS
            .iter()
            .find(|&&(_, id, ..)| id == 0x0526)
            .expect("bands row");
        let mesh = mesh(Kind::Bands, size, u32::from(id), budget);
        let mut on = [Vec::new(), Vec::new()];
        for (tri, _) in &mesh.triangles {
            for p in tri {
                let (u, v) = share(*p, size);
                if u.abs() <= EDGE {
                    on[0].push((v * 48.0).round());
                } else if (u - 1.0).abs() <= EDGE {
                    on[1].push((v * 48.0).round());
                }
            }
        }
        for side in &mut on {
            side.sort_by(f32::total_cmp);
            side.dedup();
        }
        let meets = |side: &[f32], want: &[f32]| {
            side.len() == want.len()
                && side
                    .iter()
                    .zip(want)
                    .all(|(&got, &want)| (got - want).abs() <= EDGE)
        };
        // In 48ths of `v`: the roads' u = 0 spans 172-181 and 155-164, read back from 192.
        assert!(
            meets(&on[0], &[11.0, 20.0, 28.0, 37.0]),
            "u = 0 side: {:?}",
            on[0]
        );
        // At u = 1 the roads, median and verges meet end to end from 0 to 48.
        assert!(
            meets(&on[1], &[0.0, 4.0, 22.0, 26.0, 44.0, 48.0]),
            "u = 1 side: {:?}",
            on[1]
        );
    }

    #[test]
    fn the_highway_meets_the_v_sides_and_draws_yellow_edges_and_dashes() {
        const EDGE: f32 = 1e-3;
        let &(_, id, size, budget) = ROWS
            .iter()
            .find(|&&(_, id, ..)| id == 0x051A)
            .expect("highway row");
        let params = params_for_id(0x051A);
        let mesh = mesh_with(&params, size, u32::from(id), budget);
        // The row draws the same at its budget as at a huge one.
        let huge = mesh_with(&params, size, u32::from(id), 100_000);
        assert_eq!(
            mesh.triangles.len(),
            huge.triangles.len(),
            "0x051A draws a different triangle count at budget {budget} than at a huge budget"
        );
        // The box is longer in `z`, so the band square is turned a quarter: its `v` runs along
        // the box's `x`, and its `u` is `1 - v` of the box. The spans the row names are in 48ths
        // of `u` on each `v` side of the square, the box's `x` sides. The corner-crossing verges
        // meet the first of them at its corners, `u = 0` and `u = 1`.
        let mut on = [Vec::new(), Vec::new()];
        for (tri, _) in &mesh.triangles {
            for p in tri {
                let (u, v) = share(*p, size);
                if u.abs() <= EDGE {
                    on[0].push(1.0 - v);
                } else if (u - 1.0).abs() <= EDGE {
                    on[1].push(1.0 - v);
                }
            }
        }
        for (side, want) in [
            (&on[0], [0.0, 4.0, 22.0, 26.0, 44.0, 48.0]),
            (&on[1], [4.0, 6.0, 22.0, 26.0, 42.0, 44.0]),
        ] {
            for want in want.map(|w| w / 48.0) {
                assert!(
                    side.iter().any(|&u| (u - want).abs() <= EDGE),
                    "no band meets the side at u = {want}: vertices {side:?}"
                );
            }
        }
        // Yellow edge lines and grey centre dashes are drawn.
        let count = |colour: Colour| {
            mesh.triangles
                .iter()
                .zip(&mesh.corner_colours)
                .filter(|(_, colours)| colours.iter().all(|c| *c == colour.0))
                .count()
        };
        assert!(count(swatch::YELLOW) > 0, "no yellow edge lines");
        assert!(count(swatch::ROAD_DASH) > 0, "no centre dashes");
        let bounds = Box3::from_size(size).expect("a box");
        // The first carriageway's centreline runs from (13/48, 0) to (14/48, 1) of the band
        // square: a point 1.5 m along it is in a dash, one 3 m along it is in the gap after it.
        let turned = |u: f32, v: f32| at(bounds, v, 1.0 - u);
        let length = (16.0f32.powi(2) + (22.0f32 / 48.0).powi(2)).sqrt();
        let centre = |d: f32| {
            let t = d / length;
            turned((13.0 + t) / 48.0, t)
        };
        assert_eq!(
            colour_at(&mesh, centre(1.5)),
            swatch::ROAD_DASH.0,
            "a dash 1.5 m along the first carriageway"
        );
        assert_eq!(
            colour_at(&mesh, centre(3.0)),
            swatch::ROAD.0,
            "the gap 3 m along the first carriageway"
        );
        // A point in the yellow line inset 6% of the width from the first carriageway's
        // left side, half a line width in, 5% of the way along it.
        let t = 0.05f32;
        let left48 = 4.0 + 2.0 * t;
        let width48 = 18.0 - 2.0 * t;
        let yellow48 = left48 + 0.06 * width48 + 0.285;
        assert_eq!(
            colour_at(&mesh, turned(yellow48 / 48.0, t)),
            swatch::YELLOW.0,
            "the yellow edge line"
        );
    }

    #[test]
    fn the_dashes_road_draws_four_dashes() {
        let &(_, id, size, budget) = ROWS
            .iter()
            .find(|&&(kind, ..)| kind == Kind::Road)
            .expect("dashes road row");
        let bounds = Box3::from_size(size).expect("a box");
        let mesh = mesh(Kind::Road, size, u32::from(id), budget);
        let dash_tris = mesh
            .triangles
            .iter()
            .zip(&mesh.corner_colours)
            .filter(|(_, colours)| colours.iter().all(|c| *c == swatch::ROAD_DASH.0))
            .count();
        assert_eq!(dash_tris, 8, "four dash quads, two triangles each");
        for k in 0..4u8 {
            let f = f32::from(k);
            let dash = at(bounds, (f + 0.5) / 4.0, 0.5);
            assert_eq!(colour_at(&mesh, dash), swatch::ROAD_DASH.0, "dash {k}");
            let gap = at(bounds, f / 4.0 + 0.025, 0.5);
            assert_eq!(colour_at(&mesh, gap), swatch::ROAD.0, "gap before dash {k}");
        }
        assert!(mesh.triangles.len() <= 60, "over 60 triangles");
    }

    #[test]
    fn the_roundabout_lines_leave_the_diamonds_middle_bare() {
        let &(_, id, size, budget) = ROWS
            .iter()
            .find(|&&(kind, ..)| kind == Kind::Roundabout)
            .expect("roundabout row");
        let bounds = Box3::from_size(size).expect("a box");
        let mesh = mesh(Kind::Roundabout, size, u32::from(id), budget);
        assert!(
            !covered(&mesh, at(bounds, 0.55, 0.5)),
            "the diamond's middle is drawn"
        );
        // The broken corners are bare too, while an edge's middle is drawn.
        for corner in [(0.32, 0.5), (0.55, 0.06), (0.78, 0.5), (0.55, 0.94)] {
            assert!(
                !covered(&mesh, at(bounds, corner.0, corner.1)),
                "corner {corner:?} is drawn"
            );
        }
        let mid_edge = at(bounds, 0.435, 0.28);
        assert!(covered(&mesh, mid_edge), "the W-N edge's middle is bare");
    }

    #[test]
    fn the_roundabout_arms_reach_the_box_sides() {
        const EDGE: f32 = 1e-3;
        // Along a side, a line's corner sits its half width (0.2 m) from its centreline.
        const ALONG: f32 = 0.02;
        let &(_, id, size, budget) = ROWS
            .iter()
            .find(|&&(_, id, ..)| id == 0x0543)
            .expect("roundabout row");
        let mesh = mesh(Kind::Roundabout, size, u32::from(id), budget);
        let points: Vec<(f32, f32)> = mesh
            .triangles
            .iter()
            .flat_map(|(tri, _)| tri.map(|p| share(p, size)))
            .collect();
        let reaches = |on: fn(&(f32, f32)) -> bool, along: fn(&(f32, f32)) -> f32, want: f32| {
            points
                .iter()
                .any(|p| on(p) && (along(p) - want).abs() <= ALONG)
        };
        let on_u0 = |p: &(f32, f32)| p.0.abs() <= EDGE;
        let on_u1 = |p: &(f32, f32)| (p.0 - 1.0).abs() <= EDGE;
        let on_v0 = |p: &(f32, f32)| p.1.abs() <= EDGE;
        let on_v1 = |p: &(f32, f32)| (p.1 - 1.0).abs() <= EDGE;
        assert!(
            reaches(on_u0, |p| p.1, 37.0 / 48.0),
            "no arm reaches u = 0 at v = 37/48"
        );
        assert!(
            reaches(on_u1, |p| p.1, 37.0 / 48.0),
            "no arm reaches u = 1 at v = 37/48"
        );
        assert!(
            reaches(on_v0, |p| p.0, 9.0 / 48.0),
            "no arm reaches v = 0 at u = 9/48"
        );
        assert!(
            reaches(on_v0, |p| p.0, 24.0 / 48.0),
            "no arm reaches v = 0 at u = 24/48"
        );
        assert!(
            reaches(on_v1, |p| p.0, 27.0 / 48.0),
            "no arm reaches v = 1 at u = 27/48"
        );
    }

    #[test]
    fn check_keeps_each_kinds_parameters_to_that_kind() {
        let mouths = |n: usize| {
            ["132-168", "24-60"][..n]
                .iter()
                .map(|&m| Mouth::try_from(m.to_owned()).expect("a mouth"))
                .collect()
        };
        let link = |n| Params {
            link: mouths(n),
            style: Some(Style::Centre),
            ..of(Kind::Link)
        };
        let curve = |features| Params {
            curve: Some(Curve::TopToCorner),
            features,
            ..of(Kind::Curve)
        };
        let patches = Params {
            layout: Some(Layout::EarthRight),
            ..of(Kind::Patches)
        };
        for params in [link(2), curve(vec![Feature::Lines]), patches] {
            assert!(FlatTile::check(&params).is_ok(), "{params:?}");
        }
        for params in [
            link(1),
            Params {
                style: None,
                ..link(2)
            },
            Params {
                kind: Kind::Farmland,
                ..link(2)
            },
            of(Kind::Curve),
            curve(vec![Feature::Dashes]),
            Params {
                kind: Kind::Farmland,
                ..curve(Vec::new())
            },
            of(Kind::Patches),
            Params {
                layout: Some(Layout::EarthRight),
                ..of(Kind::Farmland)
            },
            Params {
                dash_count: Some(4),
                ..road(&["w0-48", "e0-48"])
            },
        ] {
            assert!(FlatTile::check(&params).is_err(), "{params:?}");
        }
    }

    #[test]
    fn check_counts_dashes_bands_and_roundabout_lines() {
        let dashes = road_with(&["w0-48", "e0-48"], &[Feature::Straight, Feature::Dashes]);
        assert!(
            FlatTile::check(&dashes).is_ok(),
            "dashes on a straight road"
        );
        for params in [
            road_with(&["w0-48", "e0-48"], &[Feature::Dashes]),
            road_with(
                &["w0-48", "e0-48"],
                &[Feature::Straight, Feature::Dashes, Feature::Plain],
            ),
            road_with(
                &["w0-48", "e0-48", "n0-12"],
                &[Feature::Straight, Feature::Dashes],
            ),
            road_with(&["w0-48"], &[Feature::Straight, Feature::Dashes]),
        ] {
            assert!(
                FlatTile::check(&params).is_err(),
                "dashes refuse {params:?}"
            );
        }
        let good_bands = Params {
            bands: band_rows(),
            ..of(Kind::Bands)
        };
        assert!(FlatTile::check(&good_bands).is_ok(), "bands with bands");
        for params in [
            of(Kind::Bands),
            Params {
                road: vec![End::try_from("w0-48".to_owned()).expect("an end")],
                ..good_bands
            },
            Params {
                bands: band_rows(),
                ..of(Kind::Road)
            },
        ] {
            assert!(FlatTile::check(&params).is_err(), "bands refuse {params:?}");
        }
        assert!(
            Band::try_from("pink@0-48".to_owned()).is_err(),
            "an unknown band colour"
        );
        for good in [
            "verge@44-50+100-102",
            "verge@190-196+138-140",
            "verge@188-244",
            "road@4-22+122-138/dashed",
            "road@75-101+146-163/dashed",
        ] {
            assert!(Band::try_from(good.to_owned()).is_ok(), "{good}");
        }
        for bad in [
            "road@52-44",
            "road@0-193",
            "road@370-385",
            "road@0-12~0",
            "road@0-12~49",
            "road@0-12~4+20-30",
            "road@40-52^8",
            "road@4-4+122-138/dashed",
            "road@4-22+96-110+122-138/dashed",
            "median@4-22+122-138/dashed",
        ] {
            assert!(Band::try_from(bad.to_owned()).is_err(), "{bad}");
        }

        let lines = Params {
            features: vec![Feature::Lines],
            ..of(Kind::Roundabout)
        };
        assert!(FlatTile::check(&lines).is_ok(), "roundabout lines");
        for params in [
            of(Kind::Roundabout),
            Params {
                features: vec![Feature::Lines, Feature::Dashes],
                ..of(Kind::Roundabout)
            },
            Params {
                features: vec![Feature::Lines],
                ..of(Kind::Road)
            },
        ] {
            assert!(FlatTile::check(&params).is_err(), "lines refuse {params:?}");
        }
    }

    #[test]
    fn a_pool_is_water() {
        let size = [44.0, 0.0, 13.44];
        let bounds = Box3::from_size(size).expect("box");
        let pool = mesh(Kind::Pool, size, 0x0537, 200);
        assert_eq!(colour_at(&pool, at(bounds, 0.8, 0.5)), swatch::SEA.0);
    }

    #[test]
    fn ends_are_two_points_with_one_on_a_face() {
        for good in ["w24-40", "n43 e32", "s10 5,16"] {
            assert!(End::try_from(good.to_owned()).is_ok(), "{good}");
        }
        for bad in ["", "w24", "x1-2", "n24-24", "5,16 6,17", "n49 e2"] {
            assert!(End::try_from(bad.to_owned()).is_err(), "{bad}");
        }
    }
}
