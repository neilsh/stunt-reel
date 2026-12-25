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
    /// A coast with a pointed headland.
    Headland,
    /// A shore with a shallow bay, and a small islet on a sandbank off it.
    ShallowBay,
    /// A scrub point with a khaki rim running out to sea.
    ScrubPoint,
    /// A hooked spit of land, and a small rock off it.
    HookedSpit,
    /// A shore with inlets and a headland.
    JaggedBay,
    /// A scrub patch notched on its open sides.
    NotchedEast,
    /// A grass patch with notched sides.
    SideNotch,
    /// A field split in two by an inlet of bare ground.
    SplitField,
    /// A two-tone sand corner.
    SandCorner,
    /// A paved lot with a thin path off it.
    PavedLot,
    /// A road that tapers and runs on as two thin lines.
    ForkedLines,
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
            Self::ShallowBay => &[
                (
                    BandColour::Sand,
                    &[
                        [0.62, 0.73],
                        [0.50, 0.77],
                        [0.38, 0.72],
                        [0.42, 0.62],
                        [0.51, 0.56],
                        [0.59, 0.64],
                    ],
                ),
                (
                    BandColour::Field,
                    &[[0.56, 0.71], [0.49, 0.73], [0.43, 0.69], [0.50, 0.62]],
                ),
            ],
            Self::HookedSpit => &[(
                BandColour::Field,
                &[[0.14, 0.64], [0.07, 0.58], [0.05, 0.48], [0.10, 0.44]],
            )],
            Self::PavedLot => &[(
                BandColour::Dash,
                &[[0.27, 0.86], [0.27, 0.79], [0.44, 0.53], [0.46, 0.55]],
            )],
            Self::BottomNotch
            | Self::ManyArms
            | Self::Headland
            | Self::ScrubPoint
            | Self::JaggedBay
            | Self::NotchedEast
            | Self::SideNotch
            | Self::SplitField
            | Self::SandCorner
            | Self::ForkedLines => &[],
        }
    }

    /// Every run of the set.
    pub(super) fn runs(self) -> &'static [Run] {
        match self {
            Self::Headland => &[
                (
                    0,
                    0,
                    &[
                        [0.80, 0.84],
                        [0.58, 0.94],
                        [0.44, 0.92],
                        [0.26, 0.66],
                        [0.10, 0.40],
                    ],
                ),
                (
                    1,
                    0,
                    &[
                        [0.78, 0.62],
                        [0.58, 0.76],
                        [0.47, 0.74],
                        [0.32, 0.50],
                        [0.14, 0.20],
                    ],
                ),
            ],
            Self::ShallowBay => &[
                (
                    0,
                    0,
                    &[
                        [0.80, 0.42],
                        [0.62, 0.32],
                        [0.50, 0.29],
                        [0.36, 0.34],
                        [0.18, 0.43],
                    ],
                ),
                (1, 0, &[[0.70, 0.21], [0.50, 0.18], [0.30, 0.22]]),
            ],
            Self::ScrubPoint => &[
                (
                    0,
                    0,
                    &[
                        [0.72, 0.86],
                        [0.48, 0.70],
                        [0.30, 0.56],
                        [0.34, 0.40],
                        [0.44, 0.18],
                    ],
                ),
                (
                    1,
                    0,
                    &[
                        [0.76, 0.84],
                        [0.54, 0.66],
                        [0.40, 0.54],
                        [0.43, 0.38],
                        [0.49, 0.16],
                    ],
                ),
            ],
            Self::HookedSpit => &[
                (
                    0,
                    0,
                    &[
                        [0.90, 0.07],
                        [0.70, 0.16],
                        [0.50, 0.20],
                        [0.40, 0.40],
                        [0.28, 0.56],
                        [0.22, 0.48],
                        [0.23, 0.22],
                        [0.18, 0.12],
                        [0.34, 0.07],
                    ],
                ),
                (1, 0, &[[0.26, 0.91], [0.34, 0.90]]),
            ],
            Self::JaggedBay => &[(
                0,
                0,
                &[
                    [0.04, 0.24],
                    [0.12, 0.48],
                    [0.21, 0.50],
                    [0.16, 0.26],
                    [0.19, 0.12],
                    [0.34, 0.20],
                    [0.48, 0.09],
                    [0.64, 0.12],
                    [0.76, 0.28],
                    [0.90, 0.44],
                    [0.66, 0.52],
                    [0.78, 0.70],
                    [0.88, 0.86],
                    [0.70, 0.90],
                ],
            )],
            Self::NotchedEast => &[
                (0, 0, &[[0.94, 0.12]]),
                (0, 1, &[[0.90, 0.64], [0.74, 0.84], [0.60, 0.94]]),
                (
                    0,
                    2,
                    &[[0.26, 0.80], [0.45, 0.72], [0.40, 0.58], [0.20, 0.53]],
                ),
                (0, 3, &[[0.22, 0.22], [0.44, 0.20], [0.45, 0.10]]),
            ],
            Self::SideNotch => &[
                (
                    0,
                    0,
                    &[[0.66, 0.12], [0.73, 0.30], [0.76, 0.60], [0.84, 0.84]],
                ),
                (
                    0,
                    1,
                    &[
                        [0.14, 0.70],
                        [0.24, 0.58],
                        [0.20, 0.42],
                        [0.06, 0.26],
                        [0.14, 0.10],
                    ],
                ),
            ],
            Self::SplitField => &[
                (
                    0,
                    0,
                    &[[0.73, 0.82], [0.58, 0.64], [0.50, 0.44], [0.58, 0.22]],
                ),
                (1, 0, &[[0.20, 0.42], [0.44, 0.68], [0.38, 0.86]]),
            ],
            Self::SandCorner => &[
                (0, 0, &[[0.48, 0.70], [0.52, 0.55], [0.70, 0.48]]),
                (1, 0, &[[0.50, 0.83], [0.58, 0.75], [0.80, 0.76]]),
            ],
            Self::PavedLot => &[(2, 0, &[[0.20, 0.48], [0.26, 0.58]])],
            Self::ForkedLines => &[
                (0, 0, &[[0.50, 0.75], [0.50, 0.25]]),
                (1, 0, &[[0.50, 0.72], [0.50, 0.75]]),
                (2, 0, &[[0.50, 0.25], [0.50, 0.28]]),
            ],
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
