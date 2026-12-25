//! Outlines inside a `bands` tile, drawn by eye where a straight or zigzag edge loses what the
//! tile shows.
//!
//! Points are in the unit square of [`plan`](super::plan).
//! The prop sheet shows that square turned by half, so sheet `(x, y)` is `(1 - x, 1 - y)`.

use serde::Deserialize;

use super::bands::BandColour;
use super::plan::P;

/// A named set of runs for one row.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Inside {
    /// A grass patch with a deep notch from its open side to the middle.
    BottomNotch,
    /// A sandy coast with a bay, and a small green islet on a sandbank off it.
    CoveWithIslet,
    /// A grass patch with arms and notches.
    ManyArms,
}

/// A run: the band's index, the gap's index, and the points across that gap.
///
/// Gap `i` lies between the end of span `i` and the start of the next span round the perimeter.
pub(super) type Run = (usize, usize, &'static [P]);

/// An islet: an area painted over the bands.
pub(super) type Islet = (BandColour, &'static [P]);

impl Inside {
    /// The set's islets, in painting order.
    pub(super) fn islets(self) -> &'static [Islet] {
        match self {
            Self::CoveWithIslet => &[
                (
                    BandColour::Sand,
                    &[
                        [0.46, 0.90],
                        [0.34, 0.93],
                        [0.23, 0.88],
                        [0.24, 0.78],
                        [0.36, 0.73],
                        [0.45, 0.79],
                    ],
                ),
                (
                    BandColour::Field,
                    &[
                        [0.43, 0.86],
                        [0.35, 0.90],
                        [0.27, 0.86],
                        [0.31, 0.82],
                        [0.40, 0.83],
                    ],
                ),
            ],
            Self::BottomNotch | Self::ManyArms => &[],
        }
    }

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
            Self::CoveWithIslet => &[
                (
                    0,
                    0,
                    &[
                        [0.20, 0.20],
                        [0.38, 0.10],
                        [0.52, 0.07],
                        [0.64, 0.20],
                        [0.82, 0.48],
                    ],
                ),
                (
                    1,
                    0,
                    &[
                        [0.18, 0.38],
                        [0.36, 0.22],
                        [0.50, 0.16],
                        [0.60, 0.30],
                        [0.78, 0.62],
                    ],
                ),
            ],
            Self::ManyArms => &[
                (
                    0,
                    0,
                    &[
                        [0.66, 0.12],
                        [0.50, 0.24],
                        [0.58, 0.42],
                        [0.76, 0.52],
                        [0.96, 0.60],
                    ],
                ),
                (
                    0,
                    1,
                    &[
                        [0.60, 0.80],
                        [0.48, 0.70],
                        [0.38, 0.86],
                        [0.22, 0.95],
                        [0.12, 0.78],
                        [0.26, 0.62],
                        [0.10, 0.46],
                    ],
                ),
                (0, 2, &[[0.14, 0.30], [0.26, 0.16]]),
            ],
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
