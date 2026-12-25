//! A road joining two openings in the sides of a square laid on the box, such as the two legs
//! of a motorway's slip road.

use serde::Deserialize;

use super::bands::span_of;
use super::plan::{self, Lane, P, Style, square};
use super::road::Paving;
use crate::prelude::*;

/// One opening of a `link` road.
///
/// Written `a-b`, a span in 48ths of a side round the perimeter, or `a-b~d` to leave it square
/// for `d` 48ths before turning; without `~d` it leaves square for a fifth of the side.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(try_from = "String")]
pub struct Mouth {
    /// The span round the perimeter.
    span: [u16; 2],
    /// How far the road runs square to it, in 48ths.
    lead: Option<u16>,
}

impl TryFrom<String> for Mouth {
    type Error = String;

    fn try_from(text: String) -> Result<Self, String> {
        let bad = || format!("{text:?} is not an opening a-b or a-b~d in 48ths");
        let (span, lead) = match text.split_once('~') {
            Some((span, lead)) => (span, Some(lead.parse::<u16>().map_err(|_| bad())?)),
            None => (text.as_str(), None),
        };
        let span = span_of(span).filter(|[a, b]| a < b).ok_or_else(bad)?;
        Ok(Self { span, lead })
    }
}

impl Mouth {
    /// The ends of the opening's span.
    #[cfg(test)]
    pub(super) fn ends(&self) -> impl Iterator<Item = u16> {
        self.span.into_iter()
    }

    /// The opening's points, and its chord moved in by the lead.
    fn legs(self) -> Option<[Vec<P>; 2]> {
        let mouth = plan::opening(self.span);
        let depth = self.lead.map_or(0.2, |d| f32::from(d) / 48.0);
        let inner = plan::stub_by(&mouth, depth)?.to_vec();
        Some([mouth, inner])
    }
}

/// The lines of a road in `style`, as shares of its width.
fn lanes(style: Style) -> Vec<Lane> {
    let solid = |at, colour| Lane {
        at,
        colour,
        dashed: false,
    };
    let dashed = |at| Lane {
        at,
        colour: swatch::ROAD_DASH,
        dashed: true,
    };
    match style {
        Style::Centre => vec![dashed(0.29), solid(0.5, swatch::YELLOW), dashed(0.71)],
        Style::Edges => vec![
            solid(0.14, swatch::WHITE),
            solid(0.5, swatch::YELLOW),
            solid(0.86, swatch::WHITE),
        ],
        Style::Dashed => vec![
            solid(0.14, swatch::YELLOW),
            dashed(0.5),
            solid(0.86, swatch::YELLOW),
        ],
        Style::Taxiway => [0.11, 0.16, 0.5, 0.84, 0.89]
            .into_iter()
            .map(|at| solid(at, swatch::YELLOW))
            .collect(),
        Style::Plain => Vec::new(),
    }
}

/// Paints the road from the first of `ends` to the second, marked in `style`.
pub(super) fn paint(bounds: Box3, ends: &[Mouth], style: Style) -> Model {
    let [first, last] = ends else {
        return Model::new();
    };
    let (Some([start, out]), Some([end, back])) = (first.legs(), last.legs()) else {
        return Model::new();
    };
    let mut c = Paving::new(bounds);
    let (mut left, mut right): (Vec<P>, Vec<P>) = (Vec::new(), Vec::new());
    let mut width = f32::INFINITY;
    for chord in [&start, &out, &back, &end] {
        let (Some(&p), Some(&q)) = (chord.first(), chord.last()) else {
            continue;
        };
        // The ends of each cut go to the side nearer the cut before.
        let (p, q) = match (left.last(), right.last()) {
            (Some(&l), Some(&r))
                if plan::from_to(p, l) + plan::from_to(q, r)
                    > plan::from_to(q, l) + plan::from_to(p, r) =>
            {
                (q, p)
            }
            _ => (p, q),
        };
        left.push(p);
        right.push(q);
        width = width.min(plan::from_to(p, q));
        // An opening round a corner of the square: the corner beyond its chord.
        if let [a, corner, b] = chord.as_slice() {
            let [a, corner, b] = [*a, *corner, *b].map(|p| square(bounds, p));
            c.quad([a, corner, b, b], swatch::ROAD);
        }
    }
    let [left, right] = [left, right].map(|side| {
        side.into_iter()
            .map(|p| square(bounds, p))
            .collect::<Vec<_>>()
    });
    let [sx, _, sz] = bounds.size();
    let period = plan::DASH_PERIOD * f32::midpoint(sx, sz);
    let half = plan::line_share(width);
    plan::lay(&mut c, &left, &right, &lanes(style), half, period);
    let mut m = c.into_model();
    plan::mark_ground(&mut m);
    m
}
