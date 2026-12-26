//! The named layouts of the `scene` tiles (#3451), placed by eye.
//!
//! Points are `x,y` shares of the top view as the prop sheet draws it, `x` rightwards and `y`
//! downwards.

use serde::Deserialize;

use super::ground::{sheet, tassels};
use super::patches::Patch;
use crate::prelude::*;

/// A block of a scene that stands off the ground: its top view, the share of the box's height
/// it rises from and to, and its colour.
pub(super) type Block = (&'static str, f32, f32, &'static str);

/// What one scene holds.
pub(super) struct Layers {
    /// Areas painted in order, `<colour> x,y x,y x,y...`, each over those before it.
    pub paint: &'static [&'static str],
    /// The share of the box's height the paint lies at, over walls of `wall` colour.
    pub top: f32,
    /// The colour of the walls under a raised top.
    pub wall: Option<&'static str>,
    /// Blocks standing on the paint.
    pub blocks: &'static [Block],
}

const fn flat(paint: &'static [&'static str]) -> Layers {
    Layers {
        paint,
        top: 0.0,
        wall: None,
        blocks: &[],
    }
}

/// Which scene a `scene` tile draws.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Scene {
    /// A dark field with a road along its top.
    DarkByRoad,
    /// A lawn with a road down its left side and along its foot.
    LawnByRoads,
    /// A coast with a bay of sea on the right and a scrub strand.
    ShoreBay,
    /// A small corner of sea behind a strand.
    ShoreCorner,
    /// A channel with an islet.
    ShoreIslet,
    /// Open sea over a slanting coast with a spit.
    ShoreSpit,
    /// A grass spit curling round a harbour basin, open to the sea on its south, with a stub
    /// of quay.
    HarbourSpit,
    /// A ragged coast with two inlets.
    ShoreInlets,
    /// A round lake with a path round its west side.
    Lake,
    /// A pond at the top with a path running off it.
    Pond,
    /// [`Self::Pond`] with trees beside the path.
    PondWood,
    /// A lake of three arms in a lawn.
    ArmLake,
    /// Ploughed plots, a lane and pasture round a farm.
    Farm,
    /// Six field plots, the darkest large.
    PlotsDarkWest,
    /// Stubble and grain in unequal quarters.
    PlotsGrain,
    /// Pasture over strips of grain.
    PlotsStrips,
    /// Meadow with a corner of grain.
    PlotsMeadow,
    /// A broad sand field with two green plots along one end.
    PlotsSand,
    /// Stubble over pasture.
    PlotsHalves,
    /// A lawn corner with its lane and a paved square, with shrubs.
    LaneLawn,
    /// A lawn with a paved walk inside its west and north sides.
    PathLawn,
    /// A field with a slanting south side and a strip of road.
    SlantField,
    /// A triangle of turf crossed by a path.
    PathTriangle,
    /// A bed of bare earth with two rails.
    RailBed,
    /// A lawn scattered with shrubs.
    Shrubs,
    /// Patchwork squares in greens and tan.
    Camo,
    /// Two olive patches.
    Scrubs,
    /// A paved yard with two sand pits and a kerb stone.
    Yard,
    /// A round ploughed plot.
    Disc,
    /// A sand square with a dark three-armed mark.
    SandMark,
    /// An olive square with a dark key and two dots.
    OliveMark,
    /// A raised sand platform with a dark two-armed key and corner pads.
    Platform,
    /// A raised plain sand platform.
    SandDeck,
    /// A fairway bending between bunkers to a green with a flag.
    Fairway,
    /// A raised tee with a round green and a flag.
    Tee,
    /// A grey slab with a rim of red along its sides.
    RedSlab,
    /// A floor with upright white marks and a small blue box.
    MarkedFloor,
    /// A paved square with a blue wall down one side.
    WalledDeck,
    /// A grey triangle with slender masts.
    MastsTriangle,
    /// A grey field with slender masts.
    MastsField,
    /// A parallelogram slab, narrow and slanting.
    SlabSlant,
    /// A parallelogram slab, broad.
    SlabRhomb,
    /// A level-topped triangular block of turf.
    Rise,
    /// A towel in broad stripes.
    TowelStripes,
    /// A towel with three blocks down its middle.
    TowelBlocks,
    /// A towel in broad crosswise bands.
    TowelBroad,
    /// A towel in a pinwheel of four panels.
    TowelQuarters,
}

impl Scene {
    pub(super) fn layers(self) -> Layers {
        match self {
            Self::DarkByRoad => flat(&["dark 0,0 1,0 1,1 0,1", "road 0,0 1,0 1,0.05 0,0.05"]),
            Self::LawnByRoads => flat(&[
                "lawn 0,0 1,0 1,1 0,1",
                "road 0,0 0.04,0 0.04,1 0,1",
                "road 0.04,0.95 1,0.95 1,1 0.04,1",
            ]),
            Self::ShoreBay => flat(&[
                "field 0,0 1,0 1,1 0,1",
                "sea 0.56,0 1,0 1,0.94 0.82,0.78 0.66,0.62 0.52,0.44 0.62,0.22",
                "khaki 0.52,0.44 0.66,0.62 0.82,0.78 1,0.94 1,1 0.74,1 0.62,0.80 0.56,0.62",
            ]),
            Self::ShoreCorner => flat(&[
                "field 0,0 1,0 1,1 0,1",
                "khaki 0.44,0 0.54,0 1,0.44 1,0.56 0.78,0.46 0.62,0.34",
                "sea 0.54,0 1,0 1,0.44 0.80,0.32",
            ]),
            Self::ShoreIslet => flat(&[
                "field 0,0 1,0 1,1 0,1",
                "khaki 0,0 1,0.20 1,0.56 0.56,0.62 0.40,0.52 0,0.14",
                "sea 0.08,0 1,0 1,0.26 0.74,0.40 0.52,0.50 0.34,0.34",
                "khaki 0.42,0.12 0.66,0.08 0.86,0.14 0.84,0.24 0.62,0.34 0.50,0.26",
                "field 0.50,0.14 0.72,0.13 0.80,0.20 0.62,0.27",
            ]),
            Self::ShoreSpit => flat(&[
                "sea 0,0 1,0 1,1 0,1",
                "field 0,0.04 0.22,0.30 0.40,0.60 0.58,0.76 0.72,0.96 0.86,0.78 0.94,0.56 1,0.54 1,1 0,1",
            ]),
            // The lawn and the basin share their corners, so neither paints over the other.
            Self::HarbourSpit => flat(&[
                "lawn 1,0 0.94,0.22 0.78,0.48 0.64,0.67 0.56,0.57 0.42,0.57 0.24,0.64 0.13,0.76 0.14,0.87 0,0.79 0,0.69 0.14,0.53 0.38,0.38 0.64,0.24",
                "sea 0.14,0.87 0.13,0.76 0.24,0.64 0.42,0.57 0.56,0.57 0.64,0.67 0.68,0.72 0.68,0.76 0.66,0.77 0.65,0.79 0.58,0.79 0.50,0.83 0.40,0.86",
                "road 0.40,0.86 0.37,0.87 0.35,0.94 0.38,1",
            ]),
            Self::ShoreInlets => flat(&[
                "sea 0,0 1,0 1,1 0,1",
                "field 0,0 0.48,0 0.66,0.20 0.84,0.28 1,0.22 1,0.34 0.80,0.40 0.66,0.56 0.52,0.52 0.40,0.34 0.20,0.24 0.36,0.46 0.34,0.56 0.56,0.78 0.62,0.92 1,0.90 1,1 0,1",
            ]),
            Self::Lake => flat(&[
                "lawn 0,0 1,0 1,1 0,1",
                "stone 0,0.05 0.06,0.04 0.12,0.62 0.46,0.94 0.38,0.96 0.05,0.72",
                "water 0.06,0.22 0.34,0.02 0.58,0 0.80,0.12 0.97,0.40 0.92,0.66 0.94,0.86 0.66,1 0.40,0.96 0.12,0.72",
                "stone 0.88,0.90 1,0.90 1,1 0.88,1",
            ]),
            Self::Pond => flat(&[
                "lawn 0,0 1,0 1,1 0,1",
                "water 0.40,0 0.62,0 0.74,0.14 1,0.22 0.96,0.34 0.80,0.48 0.58,0.52 0.40,0.46 0.26,0.30 0.30,0.18",
                "stone 0.40,0.46 0.45,0.48 0.03,1 0,0.97",
                "stone 0.88,0 1,0 1,0.14",
            ]),
            Self::PondWood => Layers {
                paint: Self::Pond.layers().paint,
                top: 0.0,
                wall: None,
                blocks: &[
                    (
                        "dark 0.60,0.62 0.66,0.62 0.66,0.68 0.60,0.68",
                        0.0,
                        1.0,
                        "dark",
                    ),
                    (
                        "dark 0.72,0.66 0.77,0.66 0.77,0.71 0.72,0.71",
                        0.0,
                        0.8,
                        "dark",
                    ),
                    (
                        "dark 0.52,0.76 0.57,0.76 0.57,0.81 0.52,0.81",
                        0.0,
                        0.7,
                        "dark",
                    ),
                    (
                        "dark 0.78,0.80 0.85,0.80 0.85,0.87 0.78,0.87",
                        0.0,
                        1.0,
                        "dark",
                    ),
                    (
                        "dark 0.66,0.86 0.71,0.86 0.71,0.91 0.66,0.91",
                        0.0,
                        0.8,
                        "dark",
                    ),
                ],
            },
            Self::ArmLake => flat(&[
                "lawn 0,0 1,0 1,1 0,1",
                "water 0.14,0.12 0.30,0.02 0.52,0.08 0.70,0 0.96,0.22 0.80,0.42 0.98,0.60 0.86,0.68 1,0.80 0.74,0.94 0.62,0.82 0.66,0.62 0.48,0.44 0.50,0.22 0.30,0.28",
            ]),
            Self::Farm => flat(&[
                "field 0,0 1,0 1,1 0,1",
                "earth 0,0 0.46,0 0.46,0.46 0,0.46",
                "verge 0.53,0 0.72,0 0.72,0.66 0.53,0.58",
                "lawn 0.72,0 1,0 1,0.72 0.72,0.66",
                "road 0.47,0 0.52,0 0.52,0.60 0.47,0.60",
                "beige 0.54,0.62 0.66,0.64 0.60,0.72",
            ]),
            Self::PlotsDarkWest => flat(&[
                "beige 0,0 0.28,0 0.28,0.34 0,0.34",
                "lawn 0.28,0 0.54,0 0.54,0.56 0.28,0.56",
                "dark 0.54,0 1,0 1,1 0.54,1",
                "verge 0,0.34 0.28,0.34 0.28,0.56 0.36,0.56 0.36,0.76 0,0.76",
                "field 0.36,0.56 0.54,0.56 0.54,1 0,1 0,0.76 0.36,0.76",
            ]),
            Self::PlotsGrain => flat(&[
                "verge 0,0 0.56,0 0.56,0.44 0,0.44",
                "lawn 0.56,0 1,0 1,0.22 0.56,0.22",
                "wheat 0.56,0.22 1,0.22 1,1 0.56,1",
                "beige 0,0.44 0.56,0.44 0.56,1 0,1",
            ]),
            Self::PlotsStrips => flat(&[
                "field 0,0 1,0 1,0.56 0,0.56",
                "beige 0,0.56 0.22,0.56 0.22,0.76 0,0.76",
                "lawn 0,0.76 0.22,0.76 0.22,1 0,1",
                "wheat 0.22,0.56 0.46,0.56 0.46,1 0.22,1",
                "beige 0.46,0.56 1,0.56 1,1 0.46,1",
            ]),
            Self::PlotsMeadow => flat(&[
                "khaki 0,0 1,0 1,0.54 0.46,0.54 0.46,0.78 0,0.78",
                "verge 0,0.78 0.46,0.78 0.46,1 0,1",
                "wheat 0.46,0.54 1,0.54 1,1 0.46,1",
            ]),
            Self::PlotsSand => flat(&[
                "beige 0,0 1,0 1,0.72 0,0.72",
                "field 0,0.72 0.54,0.72 0.54,1 0,1",
                "lawn 0.54,0.72 1,0.72 1,1 0.54,1",
            ]),
            Self::PlotsHalves => flat(&[
                "verge 0,0 1,0 1,0.44 0.62,0.44 0.62,0.52 0,0.52",
                "field 0,0.52 0.62,0.52 0.62,0.44 1,0.44 1,1 0,1",
            ]),
            Self::LaneLawn => Layers {
                paint: &[
                    "field 0,0 1,0 1,0.94",
                    "stone 0,0 0.06,0 1,0.86 1,1 0,0.10",
                    "dash 0.74,0 1,0 1,0.46 0.74,0.46",
                ],
                top: 0.0,
                wall: None,
                blocks: &[
                    (
                        "dark 0.16,0.03 0.19,0.03 0.19,0.07 0.16,0.07",
                        0.0,
                        0.7,
                        "dark",
                    ),
                    (
                        "dark 0.34,0.10 0.37,0.10 0.37,0.14 0.34,0.14",
                        0.0,
                        1.0,
                        "dark",
                    ),
                    (
                        "dark 0.52,0.12 0.55,0.12 0.55,0.16 0.52,0.16",
                        0.0,
                        0.8,
                        "dark",
                    ),
                    (
                        "dark 0.62,0.34 0.65,0.34 0.65,0.38 0.62,0.38",
                        0.0,
                        1.0,
                        "dark",
                    ),
                    (
                        "dark 0.84,0.62 0.87,0.62 0.87,0.66 0.84,0.66",
                        0.0,
                        0.9,
                        "dark",
                    ),
                ],
            },
            Self::PathLawn => flat(&[
                "lawn 0,0 1,0 1,1 0,1",
                "stone 0.04,0.03 0.13,0.03 0.13,1 0.04,1",
                "stone 0.13,0.03 1,0.03 1,0.09 0.13,0.09",
            ]),
            Self::SlantField => flat(&[
                "field 0,0 1,0 1,1 0.88,1 0,0.56",
                "stone 0,0 0.05,0 0.05,0.50 0,0.56",
            ]),
            Self::PathTriangle => flat(&[
                "lawn 0,0 1,1 0,1",
                "stone 0,0.93 0.45,0.48 0.51,0.51 0.03,1 0,1",
            ]),
            Self::RailBed => flat(&[
                "earth 0,0 1,0 1,1 0,1",
                "stone 0,0.18 1,0.18 1,0.32 0,0.32",
                "stone 0,0.68 1,0.68 1,0.82 0,0.82",
            ]),
            Self::Shrubs => Layers {
                paint: &["lawn 0,0 1,0 1,1 0,1"],
                top: 0.0,
                wall: None,
                blocks: &[
                    (
                        "dark 0.12,0.20 0.15,0.20 0.15,0.24 0.12,0.24",
                        0.0,
                        0.8,
                        "dark",
                    ),
                    (
                        "dark 0.36,0.12 0.39,0.12 0.39,0.16 0.36,0.16",
                        0.0,
                        1.0,
                        "dark",
                    ),
                    (
                        "dark 0.66,0.20 0.69,0.20 0.69,0.24 0.66,0.24",
                        0.0,
                        0.7,
                        "dark",
                    ),
                    (
                        "dark 0.84,0.36 0.87,0.36 0.87,0.40 0.84,0.40",
                        0.0,
                        1.0,
                        "dark",
                    ),
                    (
                        "dark 0.24,0.46 0.27,0.46 0.27,0.50 0.24,0.50",
                        0.0,
                        1.0,
                        "dark",
                    ),
                    (
                        "dark 0.52,0.40 0.55,0.40 0.55,0.44 0.52,0.44",
                        0.0,
                        0.8,
                        "dark",
                    ),
                    (
                        "dark 0.44,0.66 0.47,0.66 0.47,0.70 0.44,0.70",
                        0.0,
                        0.9,
                        "dark",
                    ),
                    (
                        "dark 0.74,0.62 0.77,0.62 0.77,0.66 0.74,0.66",
                        0.0,
                        0.7,
                        "dark",
                    ),
                    (
                        "dark 0.16,0.76 0.19,0.76 0.19,0.80 0.16,0.80",
                        0.0,
                        0.7,
                        "dark",
                    ),
                    (
                        "dark 0.64,0.84 0.67,0.84 0.67,0.88 0.64,0.88",
                        0.0,
                        1.0,
                        "dark",
                    ),
                ],
            },
            Self::Camo => flat(&[
                "field 0.36,0 0.54,0 0.54,0.14 0.72,0.14 0.72,0.28 0.20,0.28 0.20,0.14 0.36,0.14",
                "beige 0.04,0.28 0.36,0.28 0.36,0.46 0.04,0.46",
                "field 0.36,0.28 0.64,0.28 0.64,0.56 0.36,0.56",
                "field 0.64,0.28 0.96,0.28 0.96,0.40 0.64,0.40",
                "beige 0.64,0.40 0.82,0.40 0.82,0.52 0.64,0.52",
                "field 0,0.46 0.22,0.46 0.22,0.62 0,0.62",
                "beige 0.22,0.56 0.50,0.56 0.50,0.74 0.22,0.74",
                "field 0.50,0.56 0.86,0.56 0.86,0.70 1,0.70 1,0.88 0.66,0.88 0.66,0.74 0.50,0.74",
                "beige 0.08,0.74 0.22,0.74 0.22,0.86 0.08,0.86",
                "field 0.22,0.74 0.46,0.74 0.46,1 0.30,1 0.30,0.86 0.22,0.86",
            ]),
            Self::Scrubs => flat(&[
                "khaki 0,0 0.22,0 0.46,0.20 0.44,0.38 0.34,0.50 0.36,0.66 0.24,0.80 0.12,0.72 0.20,0.56 0.16,0.34 0,0.28",
                "khaki 0.48,0.50 0.64,0.38 0.78,0.54 0.92,0.56 1,0.72 0.88,0.86 0.58,1 0.46,0.70",
            ]),
            Self::Yard => flat(&[
                "stone 0,0 1,0 1,1 0,1",
                "beige 0.34,0.34 0.56,0.30 0.60,0.60 0.38,0.64",
                "earth 0.66,0.44 0.84,0.44 0.84,0.66 0.66,0.66",
                "dash 0.80,0 0.90,0 0.90,0.12 0.80,0.12",
            ]),
            Self::Disc => flat(&[
                "verge 0.30,0.04 0.50,0 0.70,0.04 0.96,0.30 1,0.50 0.96,0.70 0.70,0.96 0.50,1 0.30,0.96 0.04,0.70 0,0.50 0.04,0.30",
                "earth 0.36,0.20 0.64,0.20 0.80,0.36 0.80,0.64 0.64,0.80 0.36,0.80 0.20,0.64 0.20,0.36",
                "verge 0.42,0.36 0.58,0.36 0.64,0.50 0.58,0.64 0.42,0.64 0.36,0.50",
            ]),
            Self::SandMark => flat(&[
                "beige 0,0 1,0 1,1 0,1",
                "earth 0.42,0.46 0.58,0.46 0.64,0.56 0.56,0.64 0.44,0.64 0.36,0.56",
                "earth 0.47,0.12 0.53,0.12 0.53,0.46 0.47,0.46",
                "earth 0.53,0.14 0.66,0.14 0.66,0.20 0.53,0.20",
                "earth 0.53,0.25 0.62,0.25 0.62,0.31 0.53,0.31",
                "earth 0.36,0.56 0.44,0.64 0.20,0.88 0.12,0.80",
                "earth 0.21,0.71 0.13,0.63 0.18,0.58 0.26,0.66",
                "earth 0.64,0.56 0.88,0.80 0.80,0.88 0.56,0.64",
                "earth 0.74,0.66 0.82,0.58 0.87,0.63 0.79,0.71",
            ]),
            Self::OliveMark => flat(&[
                "verge 0,0 1,0 1,1 0,1",
                "dark 0.40,0.60 0.50,0.55 0.60,0.60 0.60,0.74 0.50,0.80 0.40,0.74",
                "dark 0.47,0.16 0.53,0.16 0.53,0.57 0.47,0.57",
                "dark 0.53,0.18 0.67,0.18 0.67,0.24 0.53,0.24",
                "dark 0.53,0.30 0.63,0.30 0.63,0.36 0.53,0.36",
                "dark 0.16,0.80 0.23,0.80 0.23,0.87 0.16,0.87",
                "dark 0.77,0.80 0.84,0.80 0.84,0.87 0.77,0.87",
            ]),
            Self::Platform => Layers {
                paint: &[
                    "beige 0,0 1,0 1,1 0,1",
                    "earth 0.40,0.38 0.60,0.38 0.74,0.46 0.74,0.54 0.60,0.62 0.40,0.62 0.26,0.54 0.26,0.46",
                    "earth 0.45,0.14 0.55,0.14 0.55,0.38 0.45,0.38",
                    "earth 0.55,0.16 0.70,0.16 0.70,0.20 0.55,0.20",
                    "earth 0.55,0.25 0.66,0.25 0.66,0.29 0.55,0.29",
                    "earth 0.45,0.62 0.55,0.62 0.55,0.86 0.45,0.86",
                    "earth 0.30,0.80 0.45,0.80 0.45,0.84 0.30,0.84",
                    "earth 0.34,0.71 0.45,0.71 0.45,0.75 0.34,0.75",
                    "verge 0.08,0.05 0.20,0.05 0.20,0.12 0.08,0.12",
                    "verge 0.80,0.05 0.92,0.05 0.92,0.12 0.80,0.12",
                    "verge 0.08,0.88 0.20,0.88 0.20,0.95 0.08,0.95",
                    "verge 0.80,0.88 0.92,0.88 0.92,0.95 0.80,0.95",
                ],
                top: 1.0,
                wall: Some("earth"),
                blocks: &[],
            },
            Self::SandDeck => Layers {
                paint: &[
                    "verge 0,0 1,0 1,1 0,1",
                    "beige 0.08,0.05 0.92,0.05 0.92,0.95 0.08,0.95",
                ],
                top: 1.0,
                wall: Some("verge"),
                blocks: &[],
            },
            Self::Fairway => Layers {
                paint: &[
                    "field 0,0 1,0 1,1 0,1",
                    "beige 0,0 0.20,0 0.12,0.08 0,0.10",
                    "lawn 0.44,0.96 0.20,0.80 0.46,0.58 0.66,0.40 0.40,0.20 0.56,0.10 0.86,0.34 0.80,0.50 0.62,0.64 0.54,0.80 0.70,0.90",
                    "wheat 0.14,0.62 0.28,0.58 0.34,0.66 0.22,0.72",
                    "wheat 0.70,0.22 0.84,0.18 0.90,0.26 0.78,0.30",
                    "green 0.34,0.04 0.62,0.04 0.70,0.10 0.56,0.16 0.36,0.14 0.28,0.09",
                ],
                top: 0.5,
                wall: Some("dark"),
                blocks: &[
                    (
                        "dash 0.47,0.090 0.50,0.090 0.50,0.100 0.47,0.100",
                        0.5,
                        1.0,
                        "dash",
                    ),
                    ("rust 0.50,0.090 0.66,0.092 0.50,0.100", 0.82, 1.0, "rust"),
                ],
            },
            Self::Tee => Layers {
                paint: &[
                    "field 0.16,0.16 0.84,0.16 0.84,0.84 0.16,0.84",
                    "lawn 0.38,0.24 0.62,0.24 0.78,0.40 0.78,0.62 0.62,0.76 0.38,0.76 0.22,0.60 0.22,0.40",
                ],
                top: TEE_TOP,
                wall: None,
                blocks: &[
                    (
                        "dash 0.49,0.48 0.52,0.48 0.52,0.51 0.49,0.51",
                        TEE_TOP,
                        1.0,
                        "dash",
                    ),
                    ("rust 0.52,0.48 0.66,0.49 0.52,0.51", 0.82, 1.0, "rust"),
                ],
            },
            Self::RedSlab => Layers {
                paint: &[
                    "maroon 0,0 1,0 1,1 0,1",
                    "cream 0.03,0.05 0.97,0.05 0.97,0.95 0.03,0.95",
                ],
                top: 1.0,
                wall: Some("stone"),
                blocks: &[],
            },
            Self::MarkedFloor => Layers {
                paint: &[
                    "stone 0,0 1,0 1,1 0,1",
                    "white 0.01,0.34 0.03,0.34 0.16,0.44 0.14,0.44",
                    "white 0.01,0.54 0.03,0.54 0.16,0.64 0.14,0.64",
                    "white 0.99,0.34 0.97,0.34 0.84,0.44 0.86,0.44",
                    "white 0.99,0.54 0.97,0.54 0.84,0.64 0.86,0.64",
                ],
                top: 0.0,
                wall: None,
                blocks: &[
                    (
                        "white 0.04,0.30 0.06,0.30 0.06,0.32 0.04,0.32",
                        0.0,
                        0.8,
                        "white",
                    ),
                    (
                        "white 0.04,0.48 0.06,0.48 0.06,0.50 0.04,0.50",
                        0.0,
                        0.8,
                        "white",
                    ),
                    (
                        "white 0.12,0.86 0.14,0.86 0.14,0.88 0.12,0.88",
                        0.0,
                        0.8,
                        "white",
                    ),
                    (
                        "white 0.94,0.30 0.96,0.30 0.96,0.32 0.94,0.32",
                        0.0,
                        0.8,
                        "white",
                    ),
                    (
                        "white 0.94,0.48 0.96,0.48 0.96,0.50 0.94,0.50",
                        0.0,
                        0.8,
                        "white",
                    ),
                    (
                        "white 0.86,0.86 0.88,0.86 0.88,0.88 0.86,0.88",
                        0.0,
                        0.8,
                        "white",
                    ),
                    (
                        "towel 0.30,0.82 0.37,0.82 0.37,0.89 0.30,0.89",
                        0.0,
                        1.0,
                        "towel",
                    ),
                ],
            },
            Self::WalledDeck => Layers {
                paint: &["stone 0,0 1,0 1,1 0,1"],
                top: 1.0,
                wall: None,
                blocks: &[("towel 0.97,0 1,0 1,1 0.97,1", 0.0, 0.99, "towel")],
            },
            Self::MastsTriangle => Layers {
                paint: &["stone 0,0 1,1 0,1"],
                top: 0.0,
                wall: None,
                blocks: &[
                    (
                        "dash 0.10,0.36 0.108,0.36 0.108,0.368 0.10,0.368",
                        0.0,
                        0.8,
                        "dash",
                    ),
                    (
                        "dash 0.22,0.62 0.228,0.62 0.228,0.628 0.22,0.628",
                        0.0,
                        1.0,
                        "dash",
                    ),
                    (
                        "dash 0.40,0.52 0.408,0.52 0.408,0.528 0.40,0.528",
                        0.0,
                        0.9,
                        "dash",
                    ),
                    (
                        "dash 0.46,0.80 0.468,0.80 0.468,0.808 0.46,0.808",
                        0.0,
                        0.7,
                        "dash",
                    ),
                    (
                        "dash 0.68,0.86 0.688,0.86 0.688,0.868 0.68,0.868",
                        0.0,
                        1.0,
                        "dash",
                    ),
                ],
            },
            Self::MastsField => Layers {
                paint: &["stone 0,0 1,0 1,1 0,1"],
                top: 0.0,
                wall: None,
                blocks: &[
                    (
                        "dash 0.18,0.14 0.186,0.14 0.186,0.149 0.18,0.149",
                        0.0,
                        0.8,
                        "dash",
                    ),
                    (
                        "dash 0.34,0.22 0.346,0.22 0.346,0.229 0.34,0.229",
                        0.0,
                        1.0,
                        "dash",
                    ),
                    (
                        "dash 0.56,0.12 0.566,0.12 0.566,0.129 0.56,0.129",
                        0.0,
                        0.9,
                        "dash",
                    ),
                    (
                        "dash 0.72,0.56 0.726,0.56 0.726,0.569 0.72,0.569",
                        0.0,
                        0.7,
                        "dash",
                    ),
                    (
                        "dash 0.84,0.70 0.846,0.70 0.846,0.709 0.84,0.709",
                        0.0,
                        0.6,
                        "dash",
                    ),
                ],
            },
            Self::SlabSlant => Layers {
                paint: &["dash 0,0 0.30,0 1,1 0.70,1"],
                top: 1.0,
                wall: Some("stone"),
                blocks: &[],
            },
            Self::SlabRhomb => Layers {
                paint: &["dash 0,0 0.66,0 1,1 0.34,1"],
                top: 1.0,
                wall: Some("stone"),
                blocks: &[],
            },
            Self::Rise => flat(&[]),
            Self::TowelStripes => flat(&[
                "maroon 0,0 1,0 1,1 0,1",
                "navy 0.16,0 0.30,0 0.30,1 0.16,1",
                "cream 0.34,0 0.38,0 0.38,1 0.34,1",
                "navy 0.62,0 0.66,0 0.66,1 0.62,1",
                "navy 0.70,0 0.84,0 0.84,1 0.70,1",
            ]),
            Self::TowelBlocks => flat(&[
                "towel 0,0 1,0 1,1 0,1",
                "navy 0.34,0.08 0.66,0.08 0.66,0.22 0.34,0.22",
                "navy 0.50,0.36 0.70,0.50 0.50,0.64 0.30,0.50",
                "navy 0.34,0.78 0.66,0.78 0.66,0.92 0.34,0.92",
                "navy 0.14,0 0.17,0 0.17,1 0.14,1",
                "navy 0.83,0 0.86,0 0.86,1 0.83,1",
            ]),
            Self::TowelBroad => flat(&[
                "yellow 0,0 1,0 1,1 0,1",
                "towel 0,0.14 1,0.14 1,0.30 0,0.30",
                "towel 0,0.44 1,0.44 1,0.52 0,0.52",
                "towel 0,0.66 1,0.66 1,0.86 0,0.86",
            ]),
            Self::TowelQuarters => flat(&[
                "field 0,0 0.64,0 0.64,0.38 0,0.38",
                "maroon 0.64,0 1,0 1,0.62 0.64,0.62",
                "yellow 0.36,0.62 1,0.62 1,1 0.36,1",
                "navy 0,0.38 0.36,0.38 0.36,1 0,1",
                "cream 0.36,0.38 0.64,0.38 0.64,0.62 0.36,0.62",
            ]),
        }
    }
}

impl Scene {
    fn is_towel(self) -> bool {
        matches!(
            self,
            Self::TowelStripes | Self::TowelBlocks | Self::TowelBroad | Self::TowelQuarters
        )
    }
}

/// The narrowest piece a scene keeps, in metres.
const HAIRLINE_M: f32 = 0.002;

/// The outline of `patch` in metres, its sheet `y` squeezed into `from..to`.
fn outline(bounds: Box3, patch: &Patch, [from, to]: [f32; 2]) -> Option<Profile> {
    let points: Vec<[f32; 2]> = patch
        .points
        .iter()
        .map(|&[x, y]| sheet(bounds, x, from + y * (to - from)))
        .collect();
    Profile::poly(&points).ok()
}

/// The share of its box's height a tee's turf lies at.
const TEE_TOP: f32 = 0.6;

/// Paints `scene` into `bounds`.
pub(super) fn paint(bounds: Box3, scene: Scene) -> Model {
    let h = bounds.size()[1];
    let layers = scene.layers();
    // A towel stops short of its ends, which carry its fringe.
    let span = if scene.is_towel() {
        [0.05, 0.95]
    } else {
        [0.0, 1.0]
    };
    let mut m = Model::new();
    let mut c = Canvas::blank(bounds);
    let mut base = None;
    for patch in layers.paint.iter().filter_map(|text| Patch::parse(text)) {
        let (Some(profile), Some(colour)) = (outline(bounds, &patch, span), patch.colour.colour())
        else {
            continue;
        };
        c.paint_profile(&profile, colour);
        base.get_or_insert(profile);
    }
    // Only true hairlines: a towel's stripes are a few centimetres wide.
    c.min_width(HAIRLINE_M);
    m.push(c.into_model().translate([0.0, layers.top * h, 0.0]));
    let wall = layers
        .wall
        .and_then(|name| Patch::parse(&format!("{name} 0,0 1,0 1,1")))
        .and_then(|patch| patch.colour.colour());
    if let (Some(colour), Some(profile)) = (wall, base)
        && let Ok(solid) = Solid::extrude(&profile, Axis::Y, 0.0..layers.top * h, Caps::Neither)
    {
        m.add(solid, colour, Look::Flat);
    }
    for &(text, from, to, name) in layers.blocks {
        let Some(patch) = Patch::parse(text) else {
            continue;
        };
        let colour = Patch::parse(&format!("{name} 0,0 1,0 1,1")).and_then(|p| p.colour.colour());
        let (Some(profile), Some(colour)) = (outline(bounds, &patch, span), colour) else {
            continue;
        };
        // A block on the ground needs no floor.
        let caps = if from > 0.0 { Caps::Both } else { Caps::End };
        if let Ok(solid) = Solid::extrude(&profile, Axis::Y, from * h..to * h, caps) {
            m.add(solid, colour, Look::Flat);
        }
    }
    if scene == Scene::Tee {
        m.add(mound(bounds), swatch::FOLIAGE_DARK.darker(0.2), Look::Flat);
    }
    if scene == Scene::Rise {
        m.add(wedge(bounds), swatch::GRASS, Look::Flat);
    }
    if scene.is_towel() {
        m.push(tassels(bounds));
    }
    // A towel is cloth and a rail bed is not paving: neither takes a ground pattern.
    if scene.is_towel() || scene == Scene::RailBed {
        m.ground(GroundKind::Plain, |_| true);
    } else {
        mark(&mut m);
    }
    m
}

/// The sloping sides of a tee, up to the edge of its turf.
fn mound(bounds: Box3) -> Solid {
    let top = TEE_TOP * bounds.size()[1];
    let [base, rim] = [0.0, 0.16].map(|inset| {
        [
            [inset, inset],
            [1.0 - inset, inset],
            [1.0 - inset, 1.0 - inset],
            [inset, 1.0 - inset],
        ]
        .map(|[x, y]| sheet(bounds, x, y))
    });
    let Ok(profile) = Profile::poly(&base) else {
        return Solid::default();
    };
    let Ok(solid) = Solid::extrude(&profile, Axis::Y, 0.0..top, Caps::Neither) else {
        return Solid::default();
    };
    // Draw the top edge in to the turf's.
    let inward = |v: f32, a: f32, b: f32| v.clamp(a.min(b), a.max(b));
    solid.map(|[x, y, z]| {
        if y > 0.0 {
            [
                inward(x, rim[0][0], rim[1][0]),
                y,
                inward(z, rim[0][1], rim[2][1]),
            ]
        } else {
            [x, y, z]
        }
    })
}

/// A level-topped triangular block of turf standing on the ground.
fn wedge(bounds: Box3) -> Solid {
    let h = bounds.size()[1];
    let corners = [[0.04, 0.0], [1.0, 0.95], [0.0, 1.0]].map(|[x, y]| sheet(bounds, x, y));
    Profile::poly(&corners)
        .ok()
        .and_then(|profile| Solid::extrude(&profile, Axis::Y, 0.0..h, Caps::Both).ok())
        .unwrap_or_default()
}

/// Gives a scene's colours the ground patterns of what they stand for.
fn mark(m: &mut Model) {
    let is = |c: [u8; 3], colours: &[Colour]| colours.iter().any(|colour| c == colour.0);
    m.ground(GroundKind::Grass, |c| {
        is(
            c,
            &[
                swatch::GRASS,
                swatch::GREEN,
                swatch::VERGE,
                swatch::FOLIAGE,
                swatch::FOLIAGE_DARK,
                swatch::FOLIAGE_DARK.darker(0.2),
                swatch::FOLIAGE_OLIVE,
                swatch::FOLIAGE_OLIVE.lighter(0.08),
                swatch::SCRUB,
            ],
        )
    })
    .ground(GroundKind::Sand, |c| {
        is(
            c,
            &[
                swatch::BEACH,
                swatch::DIRT,
                swatch::GOLD,
                swatch::OCHRE,
                swatch::TRUNK,
            ],
        )
    })
    .ground(GroundKind::Tarmac, |c| {
        is(c, &[swatch::ROAD, swatch::ROAD_DASH, swatch::GREY])
    })
    .ground(GroundKind::Plain, |c| {
        is(
            c,
            &[
                swatch::DARK_BLUE,
                swatch::DARK_BLUE.darker(0.3),
                swatch::DARK_RED,
                swatch::WALL,
                swatch::WHITE,
                swatch::YELLOW,
                swatch::ROOF_BROWN,
            ],
        )
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::FitMode;

    #[test]
    fn a_scenes_field_areas_are_marked_grass() {
        let size = [32.0, 0.0, 32.0];
        let mesh = paint(Box3::from_size(size).expect("box"), Scene::Camo)
            .finish_with(size, FitMode::Exact);
        let field: Vec<usize> = (0..mesh.triangles.len())
            .filter(|&i| mesh.corner_colours[i].contains(&swatch::FOLIAGE.0))
            .collect();
        assert!(!field.is_empty());
        for i in field {
            let material = mesh
                .materials
                .slots()
                .nth(usize::from(mesh.material_slot(i)));
            assert_eq!(material.map(|m| m.ground), Some(GroundKind::Grass));
        }
    }
}
