//! Tiles drawn from where their colours meet the sides of a square laid on the box, so that each
//! meets its neighbours where the game's does.

use serde::Deserialize;

use super::Inside;
use super::plan::{self, P, square};
use super::road::{Paving, Sides};
use crate::prelude::*;

/// A band's or a base's colour name.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum BandColour {
    /// The road grey.
    Road,
    /// Lawn-green median.
    Median,
    /// Darker green verge.
    Verge,
    /// Water.
    Water,
    /// The island's sea, deeper than `water`.
    Sea,
    /// Sand.
    Sand,
    /// Pasture green, as the land behind a shore.
    Field,
    /// Olive scrub.
    Khaki,
    /// The darkest green.
    Dark,
    /// Pale bare earth, darker than a beach.
    Beige,
    /// Lawn green.
    Lawn,
    /// A road's centre dash.
    Dash,
    /// Dark brown earth.
    Earth,
    /// The brownish olive of scrub patches.
    Scrub,
    /// Beach-towel blue.
    Towel,
    /// Rust brown.
    Rust,
    /// Ripe wheat.
    Wheat,
    /// Dark red.
    Maroon,
    /// Deep blue.
    Navy,
    /// Off-white.
    Cream,
    /// Pale neutral grey.
    Stone,
    /// Bright yellow.
    Yellow,
    /// White.
    White,
    /// The brighter lawn of a fairway's green.
    Green,
    /// Grey green.
    Sage,
    /// Bare ground: the band cuts what lies under it.
    None,
}

impl BandColour {
    /// The colour of a painted band, `None` for bare ground.
    pub(super) fn colour(self) -> Option<Colour> {
        Some(match self {
            Self::Road => swatch::ROAD,
            Self::Median | Self::Lawn => swatch::GRASS,
            Self::Verge => swatch::VERGE,
            Self::Water => swatch::WATER,
            Self::Sea => swatch::SEA,
            Self::Sand => swatch::BEACH,
            Self::Field => swatch::FOLIAGE,
            Self::Khaki => swatch::FOLIAGE_OLIVE,
            Self::Dark => swatch::FOLIAGE_DARK.darker(0.2),
            Self::Beige => swatch::OCHRE,
            Self::Dash => swatch::ROAD_DASH,
            Self::Earth => swatch::TRUNK,
            Self::Scrub => swatch::SCRUB,
            Self::Towel => swatch::DARK_BLUE,
            Self::Rust => swatch::ROOF_BROWN,
            Self::Wheat => swatch::GOLD,
            Self::Maroon => swatch::DARK_RED,
            Self::Navy => swatch::DARK_BLUE.darker(0.3),
            Self::Cream => swatch::WALL,
            Self::Stone => swatch::GREY,
            Self::Yellow => swatch::YELLOW,
            Self::White => swatch::WHITE,
            Self::Green => swatch::GREEN,
            Self::Sage => swatch::FOLIAGE_OLIVE.lighter(0.08),
            Self::None => return None,
        })
    }
}

/// How far a band of one span reaches in, in 48ths of a side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reach {
    /// As a strip this deep, written `a-b~d`.
    Strip(u16),
    /// To a point this deep, written `a-b^d`.
    Tip(u16),
    /// To a point a third as far as the span's chord is long.
    Third,
}

/// One area of a tile: the perimeter spans it encloses.
///
/// Written `<colour>@<a>-<b>[+<c>-<d>...]`, each span in 48ths of a side round the perimeter,
/// past 192 wrapping round; `c-c` is one point, where the area only touches the side.
/// One span alone reaches in to a point, `a-b~d` as a strip `d` deep, `a-b^d` to a point `d`
/// deep.
/// A `/dashed` suffix makes a `road` band of two spans a marked road between them.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(try_from = "String")]
pub struct Band {
    /// The band's colour.
    colour: BandColour,
    /// Its spans, in order round the perimeter.
    spans: Vec<[u16; 2]>,
    /// How far a band of one span reaches in.
    reach: Reach,
    /// Whether this is a marked road.
    dashed: bool,
}

/// A span parsed from `a-b`.
pub(super) fn span_of(text: &str) -> Option<[u16; 2]> {
    let (a, b) = text.split_once('-')?;
    let (a, b): (u16, u16) = (a.parse().ok()?, b.parse().ok()?);
    (a <= b && b <= 384 && b - a <= 192).then_some([a, b])
}

impl TryFrom<String> for Band {
    type Error = String;

    fn try_from(text: String) -> Result<Self, String> {
        let bad = |why: &str| format!("{text:?} is not a band: {why}");
        let (name, rest) = text.split_once('@').ok_or_else(|| bad("no @"))?;
        let colour = BandColour::deserialize(serde::de::value::StrDeserializer::<
            serde::de::value::Error,
        >::new(name))
        .map_err(|_| bad("an unknown colour"))?;
        let (rest, dashed) = match rest.strip_suffix("/dashed") {
            Some(rest) => (rest, true),
            None => (rest, false),
        };
        let mut reach = Reach::Third;
        let mut spans = Vec::new();
        for part in rest.split('+') {
            let (span, deep) = if let Some((span, d)) = part.split_once('~') {
                (span, Some((d, false)))
            } else if let Some((span, d)) = part.split_once('^') {
                (span, Some((d, true)))
            } else {
                (part, None)
            };
            if let Some((d, tip)) = deep {
                let d: u16 = d.parse().map_err(|_| bad("a depth is a number"))?;
                if d == 0 || d > 48 || reach != Reach::Third {
                    return Err(bad("one depth, of 1 to 48"));
                }
                reach = if tip { Reach::Tip(d) } else { Reach::Strip(d) };
            }
            spans.push(span_of(span).ok_or_else(|| bad("a span is a-b round the perimeter"))?);
        }
        spans.sort_by_key(|&[a, _]| a % 192);
        if reach != Reach::Third && spans.len() != 1 {
            return Err(bad("a depth takes one span"));
        }
        if let Reach::Tip(_) = reach
            && !spans.iter().all(|&[a, b]| a < b && a / 48 == (b - 1) / 48)
        {
            return Err(bad("a tip's span lies on one face"));
        }
        if dashed
            && (colour != BandColour::Road
                || spans.len() != 2
                || spans.iter().any(|&[a, b]| a == b))
        {
            return Err(bad("/dashed takes a road of two spans"));
        }
        Ok(Self {
            colour,
            spans,
            reach,
            dashed,
        })
    }
}

impl Band {
    /// How many spans, and so gaps, the band has.
    pub(super) fn span_count(&self) -> usize {
        self.spans.len()
    }
}

/// The tip of a band reaching in to a point `depth` 48ths from `span`'s face: level with a
/// corner end of the span when an end is a corner of the square, and with its middle otherwise.
fn tip(span: [u16; 2], depth: u16) -> P {
    let face = (span[0] % 192) / 48;
    let [a, b] = span.map(|s| plan::perimeter(f32::from(s)));
    let along = |p: P| if face.is_multiple_of(2) { p[0] } else { p[1] };
    let corner = |p: P| {
        (p[0].abs() < 1e-6 || (p[0] - 1.0).abs() < 1e-6)
            && (p[1].abs() < 1e-6 || (p[1] - 1.0).abs() < 1e-6)
    };
    let level = if corner(a) {
        along(a)
    } else if corner(b) {
        along(b)
    } else {
        f32::midpoint(along(a), along(b))
    };
    let d = f32::from(depth) / 48.0;
    match face {
        0 => [level, d],
        1 => [1.0 - d, level],
        2 => [level, 1.0 - d],
        _ => [d, level],
    }
}

/// The outline of `band`, whose spans open at `mouths`: its spans joined in order, dented in
/// where two would join along a side, and zigzagged between them with `jag`.
/// A run of `inside` for band `index` takes the place of its gap's edge.
fn outline(
    band: &Band,
    index: usize,
    mouths: &[Vec<P>],
    jag: Option<u32>,
    inside: Option<Inside>,
) -> Vec<P> {
    let run = |gap| {
        let i = inside?;
        i.run(index, gap)
    };
    let mut outline = Vec::new();
    let count = mouths.len();
    for (i, mouth) in mouths.iter().enumerate() {
        outline.extend_from_slice(mouth);
        if let Some(points) = run(i) {
            outline.extend_from_slice(points);
            continue;
        }
        let next = mouths.get(i + 1).or_else(|| mouths.first());
        let (Some(&from), Some(&to)) = (mouth.last(), next.and_then(|m| m.first())) else {
            continue;
        };
        if let (1, Reach::Tip(_)) = (count, band.reach) {
        } else if plan::along_a_side(from, to) {
            if count > 1 || mouth.len() > 2 {
                // A bare stretch of edge: dent in so the area leaves it.
                outline.extend(plan::stub_at(&[from, to], plan::from_to(from, to) / 3.0));
            }
        } else if let Some(seed) = jag {
            outline.extend(plan::zigzag(from, to, seed));
        }
    }
    let [mouth] = mouths else {
        return outline;
    };
    // A run has drawn the only gap, so the span does not reach in as well.
    if run(0).is_some() {
        return outline;
    }
    match band.reach {
        Reach::Strip(depth) => {
            if let Some([a, b]) = plan::stub_by(mouth, f32::from(depth) / 48.0) {
                outline.extend([b, a]);
            }
        }
        Reach::Tip(depth) => {
            if let Some(&span) = band.spans.first() {
                outline.push(tip(span, depth));
            }
        }
        Reach::Third => {
            if let (true, Some(&first), Some(&last)) =
                (mouth.len() == 2, outline.first(), outline.last())
            {
                outline.extend(plan::stub_at(mouth, plan::from_to(first, last) / 3.0));
            }
        }
    }
    outline
}

/// A marked road's two cuts and its centre line, from its two openings.
struct Road {
    cuts: [[P; 2]; 2],
    line: [P; 2],
    half: f32,
}

impl Road {
    fn new(mouths: &[Vec<P>]) -> Option<Self> {
        let [from, to] = mouths else {
            return None;
        };
        let line = [plan::chord_middle(from)?, plan::chord_middle(to)?];
        let [a, b] = line;
        let half = plan::across(from, a, b)?.min(plan::across(to, a, b)?);
        let cut = |m: &[P]| Some([*m.first()?, *m.last()?]);
        Some(Self {
            cuts: [cut(from)?, cut(to)?],
            line,
            half,
        })
    }
}

/// Paints `base` over the box, then each band over what lies under it, then the marked roads.
///
/// A marked road is laid lane by lane in place of what lies under it; a tile with a strip band,
/// which lies inside a road, has its lines painted over everything instead.
pub(super) fn paint(
    bounds: Box3,
    base: Option<BandColour>,
    bands: &[Band],
    jag: Option<u32>,
    inside: Option<Inside>,
) -> Model {
    let mut c = match base.and_then(BandColour::colour) {
        Some(colour) => Canvas::filled(bounds, colour),
        None => Canvas::blank(bounds),
    };
    let mut roads = Vec::new();
    for (index, band) in bands.iter().enumerate() {
        let mouths: Vec<Vec<P>> = band.spans.iter().map(|&s| plan::opening(s)).collect();
        if band.dashed {
            roads.extend(Road::new(&mouths));
        }
        plan::polygon(
            &mut c,
            bounds,
            &outline(band, index, &mouths, jag, inside),
            band.colour.colour(),
        );
    }
    for &(colour, points) in inside.map_or(&[][..], Inside::islets) {
        plan::polygon(&mut c, bounds, points, colour.colour());
    }
    let over = bands.iter().any(|b| matches!(b.reach, Reach::Strip(_)));
    let mut lanes = Paving::new(bounds);
    for road in &roads {
        if over {
            let line = plan::reach_out(&road.line);
            plan::dashed_markings(&mut c, bounds, &line, road.half);
            continue;
        }
        let [a, b] = road.cuts.map(|cut| cut.map(|p| square(bounds, p)));
        let sides = Sides::straight(a, b);
        if let Ok(quad) = Profile::poly(&sides.quad()) {
            c.cut(&quad);
        }
        sides.paint(&mut lanes, false, true, swatch::ROAD, swatch::YELLOW);
    }
    c.min_width(plan::HAIRLINE_M);
    let mut m = c.into_model();
    m.push(lanes.into_model());
    plan::mark_ground(&mut m);
    m
}

#[cfg(test)]
mod tests {
    use super::super::plan::square;
    use super::super::{FlatTile, Kind, Params};
    use super::*;

    #[derive(serde::Deserialize)]
    struct Pack {
        recipe: Vec<Row>,
    }

    #[derive(serde::Deserialize)]
    struct Row {
        id: u16,
        recipe: String,
        params: toml::Value,
    }

    /// The `flat_tile` rows of the pack, each with its `shapes.csv` box.
    fn rows() -> Vec<(u16, Box3, Params)> {
        const PACK: &str = include_str!("../../../../../data/open/packs/stunt-gen/flat_tile.toml");
        const SHAPES: &str = include_str!("../../../../../data/open/shapes.csv");
        let pack: Pack = toml::from_str(PACK).expect("the pack reads");
        let size = |id: u16| {
            let want = format!("0x{id:04X},");
            let line = SHAPES
                .lines()
                .find(|l| l.starts_with(&want))
                .expect("a shape row");
            let n: Vec<f32> = line
                .split(',')
                .skip(2)
                .take(6)
                .map(|v| v.parse().expect("a number"))
                .collect();
            [n[3] - n[0], 0.0, n[5] - n[2]]
        };
        pack.recipe
            .into_iter()
            .filter(|r| r.recipe == "flat_tile")
            .map(|r| {
                let bounds = Box3::from_size(size(r.id)).expect("a box");
                (r.id, bounds, r.params.try_into().expect("flat_tile params"))
            })
            .collect()
    }

    /// The army camp of `ARMYATTK.FLM` shows through the notch of 0x0795.
    #[test]
    fn the_camp_notch_stays_bare() {
        let (_, bounds, params) = rows()
            .into_iter()
            .find(|&(id, _, _)| id == 0x0795)
            .expect("the row");
        let mesh = draw(0x0795, bounds, &params, 200);
        let covers = |p: P| {
            let [x, z] = square(bounds, p);
            mesh.triangles.iter().any(|([a, b, c], _)| {
                let side = |u: [f32; 3], v: [f32; 3]| {
                    (v[0] - u[0]) * (z - u[2]) - (v[2] - u[2]) * (x - u[0])
                };
                let sides = [side(*a, *b), side(*b, *c), side(*c, *a)];
                sides.iter().all(|&s| s >= 0.0) || sides.iter().all(|&s| s <= 0.0)
            })
        };
        for bare in [[0.5, 0.2], [0.4, 0.3], [0.6, 0.4]] {
            assert!(!covers(bare), "{bare:?} is painted");
        }
        for painted in [[0.5, 0.8], [0.1, 0.5], [0.9, 0.2]] {
            assert!(covers(painted), "{painted:?} is bare");
        }
    }

    /// Inside points stay clear of the sides, so nothing new touches a neighbouring tile, and
    /// each such row fits its floor budget whole.
    #[test]
    fn inside_rows_stay_off_the_sides_and_within_the_floor() {
        let mut checked = 0;
        for (id, bounds, params) in rows() {
            let Some(inside) = params.inside else {
                continue;
            };
            checked += 1;
            let islets = inside.islets().iter().map(|&(_, points)| points);
            for points in inside
                .runs()
                .iter()
                .map(|&(_, _, points)| points)
                .chain(islets)
            {
                for p in points {
                    assert!(
                        p.iter().all(|v| (0.02..=0.98).contains(v)),
                        "0x{id:04X} {p:?} nears a side"
                    );
                }
            }
            assert_eq!(
                draw(id, bounds, &params, FlatTile::FLOOR).triangles.len(),
                draw(id, bounds, &params, 4000).triangles.len(),
                "0x{id:04X} is cut short"
            );
        }
        assert!(checked > 0, "no inside row checked");
    }

    /// The modern look draws grass and earth as ground.
    #[test]
    fn shore_land_and_pale_earth_are_marked_as_ground() {
        for (id, colour, ground) in [
            (0x0288, swatch::FOLIAGE, GroundKind::Grass),
            (0x039D, swatch::OCHRE, GroundKind::Sand),
        ] {
            let (_, bounds, params) = rows()
                .into_iter()
                .find(|&(row, _, _)| row == id)
                .expect("the row");
            let mesh = draw(id, bounds, &params, FlatTile::FLOOR);
            let table: Vec<_> = mesh.materials.slots().copied().collect();
            let mut painted = 0;
            for (i, corners) in mesh.corner_colours.iter().enumerate() {
                if corners[0] != colour.0 {
                    continue;
                }
                painted += 1;
                let material = table.get(usize::from(mesh.material_slot(i)));
                assert_eq!(material.map(|m| m.ground), Some(ground), "0x{id:04X}");
            }
            assert!(painted > 0, "0x{id:04X} paints none");
        }
    }

    #[test]
    fn inside_is_refused_where_it_cannot_be_drawn() {
        let base = rows()
            .into_iter()
            .find(|&(id, _, _)| id == 0x0795)
            .expect("the row")
            .2;
        FlatTile::check(&base).expect("the row checks");
        let jagged = Params {
            jag: Some(1),
            ..base.clone()
        };
        let no_band = Params {
            bands: Vec::new(),
            ..base.clone()
        };
        let road = Params {
            kind: Kind::Road,
            bands: Vec::new(),
            road: ["w0-48", "e0-48"]
                .map(|e| toml::Value::from(e).try_into().expect("an end"))
                .to_vec(),
            ..base
        };
        for (bad, why) in [
            (jagged, "inside takes no jag"),
            (no_band, "inside names a gap the bands lack"),
            (road, "inside belong to the bands kind"),
        ] {
            let error = FlatTile::check(&bad).expect_err(why).to_string();
            assert!(error.contains(why), "{error} is not {why}");
        }
    }

    /// The mesh of `id`'s row at `budget`.
    fn draw(
        id: u16,
        bounds: Box3,
        params: &Params,
        budget: u32,
    ) -> stunt_core::world::OpenModelMesh {
        let site = Site {
            size: bounds.size(),
            seed: u32::from(id),
            budget,
        };
        let mut m = Model::new();
        FlatTile::build(params, &site, &mut m);
        m.finish_with(bounds.size(), FlatTile::FIT)
    }

    /// Every span a row names ends at a vertex on the box side, so that neighbouring tiles'
    /// colours meet where the row says.
    #[test]
    fn every_row_meets_the_sides_where_its_spans_end() {
        let mut missing = Vec::new();
        let mut checked = 0;
        for (id, bounds, params) in rows() {
            let mut points: Vec<[f32; 2]> = Vec::new();
            match params.kind {
                Kind::Bands => {
                    for (i, band) in params.bands.iter().enumerate() {
                        if band.colour.colour().is_none() && params.base.is_none() {
                            continue;
                        }
                        // An end inside a later band's span is painted over.
                        let covered = |e: u16| {
                            params.bands.iter().skip(i + 1).any(|later| {
                                later
                                    .spans
                                    .iter()
                                    .any(|&[a, b]| [e, e + 192].iter().any(|&e| a < e && e < b))
                            })
                        };
                        // Where two spans of one band meet, the area runs on past the end.
                        let joined = |j: usize, e: u16| {
                            band.spans.iter().enumerate().any(|(k, &[a, b])| {
                                k != j && [e % 192, e % 192 + 192].iter().any(|&e| a <= e && e <= b)
                            })
                        };
                        for (j, span) in band.spans.iter().enumerate() {
                            points.extend(
                                span.iter()
                                    .filter(|&&e| !covered(e) && !joined(j, e))
                                    .map(|&e| square(bounds, plan::perimeter(f32::from(e)))),
                            );
                        }
                    }
                }
                Kind::Link => {
                    for mouth in &params.link {
                        points.extend(
                            mouth
                                .ends()
                                .map(|e| square(bounds, plan::perimeter(f32::from(e)))),
                        );
                    }
                }
                Kind::Road => points.extend(params.road.iter().flat_map(|e| e.cut(bounds))),
                _ => continue,
            }
            let site = Site {
                size: bounds.size(),
                seed: u32::from(id),
                budget: 4000,
            };
            let mut m = Model::new();
            FlatTile::build(&params, &site, &mut m);
            let mesh = m.finish_with(bounds.size(), FlatTile::FIT);
            checked += 1;
            for [x, z] in points {
                if !mesh
                    .triangles
                    .iter()
                    .flat_map(|(tri, _)| tri)
                    .any(|v| (v[0] - x).hypot(v[2] - z) < 0.02)
                {
                    missing.push(format!("0x{id:04X} ({x}, {z})"));
                }
            }
        }
        assert!(checked > 100, "only {checked} rows checked");
        assert!(missing.is_empty(), "no vertex at {missing:#?}");
    }
}
