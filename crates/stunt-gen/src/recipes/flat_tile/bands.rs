//! Perimeter-span bands: quads between two spans, and wedges tapering in from one span.

use serde::Deserialize;

use super::road::Paving;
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
/// Every number is in 48ths of a side round the perimeter, and each span lies on one face.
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
}

/// The face `0..4` a span lies on, if it lies on one face of the square.
fn face_of(span: [u16; 2]) -> Option<usize> {
    let [a, b] = span;
    (0..4u16)
        .find(|&k| a >= 48 * k && b <= 48 * (k + 1))
        .map(usize::from)
}

/// A span parsed from `a-b`, in 48ths round the perimeter.
fn span_of(text: &str, whole: &str, point: bool) -> Result<[u16; 2], String> {
    let bad = || {
        format!("{whole:?} is not a band with perimeter spans in 48ths on one face of the square")
    };
    let (a, b) = text.split_once('-').ok_or_else(bad)?;
    let a: u16 = a.parse().map_err(|_| bad())?;
    let b: u16 = b.parse().map_err(|_| bad())?;
    if a > b || (a == b && !point) || b > 192 || face_of([a, b]).is_none() {
        return Err(bad());
    }
    Ok([a, b])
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
        if let Some((a, b)) = rest.split_once('+') {
            if rest.contains('~') {
                return Err(bad());
            }
            return Ok(Self {
                colour,
                first: span_of(a, &text, false)?,
                second: Some(span_of(b, &text, true)?),
                depth: None,
            });
        }
        let (a, depth) = rest.split_once('~').ok_or_else(bad)?;
        let depth: u16 = depth.parse().map_err(|_| bad())?;
        if depth == 0 || depth > 48 {
            return Err(bad());
        }
        Ok(Self {
            colour,
            first: span_of(a, &text, false)?,
            second: None,
            depth: Some(depth),
        })
    }
}

/// The `(u, v)` of perimeter position `s`, in 48ths of a side.
fn point48(s: u16) -> [f32; 2] {
    let s = f32::from(s.min(192));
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
    super::at(bounds, u / 48.0, v / 48.0)
}

/// The point at 48ths `(u, v)` in `bounds`, not necessarily on the perimeter.
fn at48(bounds: Box3, u: f32, v: f32) -> [f32; 2] {
    super::at(bounds, u / 48.0, v / 48.0)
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

/// Whether segments `a-b` and `c-d` cross at a point interior to both.
fn cross(a: [f32; 2], b: [f32; 2], c: [f32; 2], d: [f32; 2]) -> bool {
    let turn = |p: [f32; 2], q: [f32; 2], r: [f32; 2]| {
        (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0])
    };
    let (t1, t2, t3, t4) = (turn(c, d, a), turn(c, d, b), turn(a, b, c), turn(a, b, d));
    ((t1 > 0.0) != (t2 > 0.0))
        && ((t3 > 0.0) != (t4 > 0.0))
        && t1 != 0.0
        && t2 != 0.0
        && t3 != 0.0
        && t4 != 0.0
}

/// The squared distance between `a` and `b`.
fn dist2(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)
}

/// Paints every band in `bounds`; the row keeps its bands apart, as overlap is not checked.
pub(super) fn paint(bounds: Box3, bands: &[Band]) -> Model {
    let mut c = Paving::new(bounds);
    for band in bands {
        let colour = band.colour.colour();
        let a = [point(bounds, band.first[0]), point(bounds, band.first[1])];
        if let Some(second) = band.second {
            let b = [point(bounds, second[0]), point(bounds, second[1])];
            // Pair the points so the sides do not cross, preferring the shorter sides.
            let straight = [a[0], b[0], b[1], a[1]];
            let crossed = [a[0], b[1], b[0], a[1]];
            let pick = |quad: [[f32; 2]; 4]| {
                (
                    cross(quad[0], quad[1], quad[3], quad[2]),
                    dist2(quad[0], quad[1]) + dist2(quad[3], quad[2]),
                )
            };
            let quad = if pick(straight).0 && !pick(crossed).0 {
                crossed
            } else if pick(crossed).0 && !pick(straight).0 {
                straight
            } else if pick(crossed).1 < pick(straight).1 {
                crossed
            } else {
                straight
            };
            c.quad(quad, colour);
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
    c.into_model()
}
