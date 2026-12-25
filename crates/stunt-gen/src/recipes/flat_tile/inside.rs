//! Outlines inside a `bands` tile, drawn by eye where a straight or zigzag edge loses what the
//! tile shows.
//!
//! Points are in the unit square of [`plan`](super::plan).
//! The prop sheet shows that square turned by half, so sheet `(x, y)` is `(1 - x, 1 - y)`.

use serde::Deserialize;

use super::plan::P;

/// A named set of runs for one row.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Inside {
    /// A grass patch with a deep notch from its open side to the middle.
    BottomNotch,
}

/// A run: the band's index, the gap's index, and the points across that gap.
///
/// Gap `i` lies between the end of span `i` and the start of the next span round the perimeter.
pub(super) type Run = (usize, usize, &'static [P]);

impl Inside {
    /// Every run of the set.
    pub(super) fn runs(self) -> &'static [Run] {
        match self {
            Self::BottomNotch => &[(
                0,
                0,
                &[
                    [0.20, 0.24],
                    [0.36, 0.42],
                    [0.50, 0.53],
                    [0.70, 0.50],
                    [0.74, 0.30],
                ],
            )],
        }
    }

    /// The run across gap `gap` of band `band`.
    pub(super) fn run(self, band: usize, gap: usize) -> Option<&'static [P]> {
        self.runs()
            .iter()
            .find(|&&(b, g, _)| (b, g) == (band, gap))
            .map(|&(_, _, points)| points)
    }
}
