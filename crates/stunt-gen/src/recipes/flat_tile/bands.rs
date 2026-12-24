//! Perimeter-span bands: quads between two spans, and wedges tapering in from one span.

use serde::Deserialize;

use super::road::{Paving, Sides};
use crate::prelude::*;

/// A band's colour name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum BandColour {
    /// `road`: the legacy road grey, ground tarmac.
    Road,
    /// `median`: `swatch::GRASS`, ground grass.
    Median,
    /// `verge`: `swatch::GRASS` darkened, ground grass.
    Verge,
}

impl BandColour {
    /// The band's paint.
    fn colour(self) -> Colour {
        match self {
            Self::Road => super::LEGACY_ROAD,
            Self::Median => swatch::GRASS,
            Self::Verge => swatch::GRASS.darker(0.3),
        }
    }
}

/// One band, joining or wedging in from perimeter spans.
///
/// Written `<colour>@<a>-<b>+<c>-<d>`, or `<colour>@<a>-<b>~<depth>` for a wedge; a second span
/// with `c == d` is one point, so the band tapers to it.
/// Every number is in 48ths of a side round the perimeter of a square laid on the box, turned a
/// quarter where the box is longer in `z`.
/// A two-span band's spans may cross a corner of the square (a span runs at most 48ths, and
/// past 192 back to the start of the perimeter); a wedge span lies on one face.
/// A `/dashed` suffix makes a `road` band a marked road, painted lane by lane: each of its two
/// spans lies on one face, and the faces are opposite.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(try_from = "String")]
pub struct Band {
    /// The band's colour.
    colour: BandColour,
    /// The first span, in 48ths round the perimeter.
    first: [u16; 2],
    /// The second span, for a two-span band.
    second: Option<[u16; 2]>,
    /// How far the tip sits in from the span's face, for a wedge.
    depth: Option<u16>,
    /// Whether this is a marked road (`/dashed`), between opposite faces.
    dashed: bool,
}

/// The face `0..4` a span lies on, if it lies on one face of the square.
fn face_of(span: [u16; 2]) -> Option<usize> {
    let [a, b] = span;
    (0..4u16)
        .find(|&k| a >= 48 * k && b <= 48 * (k + 1))
        .map(usize::from)
}

/// A span parsed from `a-b`, in 48ths round the perimeter.
///
/// A wedge span (`wedge`) lies on one face; any other span may cross a corner: `a <= b <= 240`
/// with `b - a <= 48`, and `a < b` unless `point` allows one point, as a second span may be.
fn span_of(text: &str, whole: &str, point: bool, wedge: bool) -> Result<[u16; 2], String> {
    let bad = || {
        format!(
            "{whole:?} is not a band with perimeter spans in 48ths, at most 48 long, \
             a wedge span on one face of the square"
        )
    };
    let (a, b) = text.split_once('-').ok_or_else(bad)?;
    let a: u16 = a.parse().map_err(|_| bad())?;
    let b: u16 = b.parse().map_err(|_| bad())?;
    let ok = if wedge {
        a < b && b <= 192 && face_of([a, b]).is_some()
    } else {
        a <= b && b <= 240 && b - a <= 48 && (a < b || point)
    };
    if !ok {
        return Err(bad());
    }
    Ok([a, b])
}

/// Whether faces `a` and `b` of the square are opposite: on one axis, not the same face.
fn opposite(a: usize, b: usize) -> bool {
    a != b && a % 2 == b % 2
}

impl TryFrom<String> for Band {
    type Error = String;

    fn try_from(text: String) -> Result<Self, String> {
        let bad = || {
            format!(
                "{text:?} is not a band: <colour>@<a>-<b>+<c>-<d> or <colour>@<a>-<b>~<depth>, \
                 in 48ths round the perimeter"
            )
        };
        let (name, rest) = text.split_once('@').ok_or_else(bad)?;
        let colour = match name {
            "road" => BandColour::Road,
            "median" => BandColour::Median,
            "verge" => BandColour::Verge,
            _ => {
                return Err(format!(
                    "{text:?} names no band colour: road, median or verge"
                ));
            }
        };
        let (rest, dashed) = match rest.strip_suffix("/dashed") {
            Some(rest) => (rest, true),
            None => (rest, false),
        };
        if dashed && colour != BandColour::Road {
            return Err(format!(
                "{text:?} is not a marked road: /dashed takes the road colour"
            ));
        }
        if dashed && rest.contains('~') {
            return Err(format!(
                "{text:?} is not a marked road: /dashed takes two spans on opposite faces"
            ));
        }
        if let Some((a, b)) = rest.split_once('+') {
            if b.contains('~') {
                return Err(bad());
            }
            let first = span_of(a, &text, false, false)?;
            let second = span_of(b, &text, true, false)?;
            if dashed {
                let marked = second[0] < second[1]
                    && face_of(first)
                        .zip(face_of(second))
                        .is_some_and(|(fa, fb)| opposite(fa, fb));
                if !marked {
                    return Err(format!(
                        "{text:?} is not a marked road: /dashed takes two spans, each on one \
                         face, on opposite faces"
                    ));
                }
            }
            return Ok(Self {
                colour,
                first,
                second: Some(second),
                depth: None,
                dashed,
            });
        }
        if dashed {
            return Err(format!(
                "{text:?} is not a marked road: /dashed takes two spans on opposite faces"
            ));
        }
        let (a, depth) = rest.split_once('~').ok_or_else(bad)?;
        let depth: u16 = depth.parse().map_err(|_| bad())?;
        if depth == 0 || depth > 48 {
            return Err(bad());
        }
        Ok(Self {
            colour,
            first: span_of(a, &text, false, true)?,
            second: None,
            depth: Some(depth),
            dashed: false,
        })
    }
}

/// The `(u, v)` of perimeter position `s`, in 48ths of a side, reduced round the perimeter.
fn point48(s: u16) -> [f32; 2] {
    let s = f32::from(s % 192);
    if s <= 48.0 {
        [s, 0.0]
    } else if s <= 96.0 {
        [48.0, s - 48.0]
    } else if s <= 144.0 {
        [144.0 - s, 48.0]
    } else {
        [0.0, 192.0 - s]
    }
}

/// The point at perimeter position `s` in `bounds`.
fn point(bounds: Box3, s: u16) -> [f32; 2] {
    let [u, v] = point48(s);
    at48(bounds, u, v)
}

/// The point at 48ths `(u, v)` of the band square laid on `bounds`, not necessarily on the
/// perimeter: the square's `u` runs along `x`, and in a box longer in `z` the square is turned a
/// quarter, its `v` along `x` and its `u`, reversed, along `z`.
fn at48(bounds: Box3, u: f32, v: f32) -> [f32; 2] {
    let [sx, _, sz] = bounds.size();
    if sz > sx {
        super::at(bounds, v / 48.0, 1.0 - u / 48.0)
    } else {
        super::at(bounds, u / 48.0, v / 48.0)
    }
}

/// The tip of a wedge from `span`, `depth` 48ths in from its face, straight in.
///
/// The tip sits level with a corner end of the span when an end is a corner of the square,
/// and level with the middle of the span otherwise.
fn tip48(span: [u16; 2], depth: u16) -> [f32; 2] {
    let face = face_of(span).unwrap_or(0);
    let [a, b] = span.map(point48);
    let along = |p: [f32; 2]| if face.is_multiple_of(2) { p[0] } else { p[1] };
    let corner = |p: [f32; 2]| {
        (p[0].abs() < 1e-6 || (p[0] - 48.0).abs() < 1e-6)
            && (p[1].abs() < 1e-6 || (p[1] - 48.0).abs() < 1e-6)
    };
    let level = if corner(a) {
        along(a)
    } else if corner(b) {
        along(b)
    } else {
        f32::midpoint(along(a), along(b))
    };
    let d = f32::from(depth);
    match face {
        0 => [level, d],
        1 => [48.0 - d, level],
        2 => [level, 48.0 - d],
        _ => [d, level],
    }
}

/// The perimeter positions of a two-span band, in cyclic order round the square: every span's
/// end points plus any square corners inside a span, each reduced modulo 192, sorted and
/// deduped. Points on a square's boundary in cyclic order always form a convex polygon.
fn polygon_of(first: [u16; 2], second: [u16; 2]) -> Vec<u16> {
    let mut positions: Vec<u16> = Vec::new();
    for span in [first, second] {
        positions.push(span[0] % 192);
        positions.push(span[1] % 192);
        for corner in [0, 48, 96, 144, 192] {
            if span[0] <= corner && corner <= span[1] {
                positions.push(corner % 192);
            }
        }
    }
    positions.sort_unstable();
    positions.dedup();
    positions
}

/// Paints every band in `bounds`; the row keeps its bands apart, as overlap is not checked.
pub(super) fn paint(bounds: Box3, bands: &[Band]) -> Model {
    let mut c = Paving::new(bounds);
    for band in bands {
        let colour = band.colour.colour();
        let a = [point(bounds, band.first[0]), point(bounds, band.first[1])];
        if band.dashed {
            let Some(second) = band.second else {
                continue;
            };
            let b = [point(bounds, second[0]), point(bounds, second[1])];
            Sides::straight(a, b).paint(&mut c, false, true, super::LEGACY_ROAD, swatch::YELLOW);
        } else if let Some(second) = band.second {
            // One convex polygon, fan-triangulated from its first point: `Paving::quad` drops
            // the degenerate second triangle of each fan quad, leaving one triangle a step.
            let polygon: Vec<[f32; 2]> = polygon_of(band.first, second)
                .iter()
                .map(|&s| point(bounds, s))
                .collect();
            if let Some(&p) = polygon.first() {
                for step in polygon.windows(2).skip(1) {
                    if let &[q, r] = step {
                        c.quad([p, q, r, r], colour);
                    }
                }
            }
        } else if let Some(depth) = band.depth {
            let tip = tip48(band.first, depth);
            c.quad(
                [
                    a[0],
                    a[1],
                    at48(bounds, tip[0], tip[1]),
                    at48(bounds, tip[0], tip[1]),
                ],
                colour,
            );
        }
    }
    let mut m = c.into_model();
    // A marked road's paint lies on tarmac, not on a colour the modern look may take for water.
    m.ground(GroundKind::Tarmac, |c| {
        c == swatch::YELLOW.0 || c == swatch::ROAD_DASH.0
    });
    m
}
