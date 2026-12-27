//! The island airfield's own ground tiles, ported from the legacy painters in `stunt-core`:
//! runways, taxiways, aprons, designators, the taxiway spurs, the windsock circle and the
//! rail yard's lines.
//!
//! The runway and designator layouts are the legacy canvas rectangles in 48ths of a side,
//! laid on the box through [`plan::square`], which turns a square a quarter onto a box
//! longer in `z` exactly as the legacy fit did.
//! Every flat painted mark (centre dashes, threshold bars, slab joints, lines, tees and the
//! windsock ring) is a decal on the plain ground under it, laid after that ground is marked,
//! so the ground is never cut around a mark.
//! Designator glyphs on bare ground have no face under them and stay ordinary faces.

use serde::Deserialize;
use stunt_core::contracts::MODE_13H_PALETTE;
use stunt_core::world::GLYPHS;

use super::Kind;
use super::plan::{self, P};
use super::road::Paving;
use crate::prelude::*;

/// The colour of legacy palette paint `index`: the raw entry, which the loader recolours as it
/// did the legacy draw. 38 and 39 are authored as their recoloured values, since raw they snap
/// to a brown entry.
#[expect(
    clippy::indexing_slicing,
    reason = "a palette index is one of 256 table entries"
)]
const fn paint_idx(index: u8) -> Colour {
    let (r, g, b) = match index {
        38 => (91, 101, 115),
        39 => (98, 108, 122),
        _ => MODE_13H_PALETTE[index as usize],
    };
    Colour::rgb(r, g, b)
}

/// The legacy painter's white marking (63), yellow line (84) and designator paint (52).
const MARKING: Colour = paint_idx(63);
const YELLOW: Colour = paint_idx(84);
/// The airfield grey (38) the strips and runways are laid in, and the airfield ends' too.
pub(super) const ASPHALT: Colour = paint_idx(38);

/// Which airfield layout a tile draws.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Plan {
    /// Two parallel runways between taxiway strips: the legacy pieces
    /// `grey@0-6,0-48:grey@42-48,0-48:runway@8-19,0-48:runway@29-40,0-48`.
    ParallelRunways,
    /// The `26` designator filling its tile: `paint@t26/2/0-48,0-48`.
    #[serde(rename = "designator_26")]
    Designator26,
    /// The stands apron: `flat:apron:stands:48x80:2`.
    Stands,
    /// The tiedown apron: `flat:apron:tiedown:64x44:5`.
    Tiedown,
    /// The windsock circle: `flat:windsock:12x16`.
    Windsock,
    /// A taxiway spur holding at 35: `flat:spur:24x128:35-:none:grey@160-320`.
    #[serde(rename = "spur_35_minus")]
    Spur35Minus,
    /// A taxiway spur holding at 20: `flat:spur:24x128:20+:none:grey@118-272`.
    #[serde(rename = "spur_20_plus")]
    Spur20Plus,
    /// The rail yard's lines and blocks: `scenery:yard:lines`.
    YardLines,
    /// 0x04B7.
    #[serde(rename = "tile_04b7")]
    Tile04B7,
    /// 0x04B8.
    #[serde(rename = "tile_04b8")]
    Tile04B8,
    /// 0x04BB, 0x04BC.
    #[serde(rename = "tile_04bb")]
    Tile04BB,
    /// 0x04BF.
    #[serde(rename = "tile_04bf")]
    Tile04BF,
    /// 0x04C0.
    #[serde(rename = "tile_04c0")]
    Tile04C0,
    /// 0x04C6.
    #[serde(rename = "tile_04c6")]
    Tile04C6,
    /// 0x04C7.
    #[serde(rename = "tile_04c7")]
    Tile04C7,
    /// 0x04C8.
    #[serde(rename = "tile_04c8")]
    Tile04C8,
    /// 0x04C9.
    #[serde(rename = "tile_04c9")]
    Tile04C9,
    /// 0x04CA.
    #[serde(rename = "tile_04ca")]
    Tile04CA,
    /// 0x04CB.
    #[serde(rename = "tile_04cb")]
    Tile04CB,
    /// 0x04CC.
    #[serde(rename = "tile_04cc")]
    Tile04CC,
    /// 0x04CD.
    #[serde(rename = "tile_04cd")]
    Tile04CD,
    /// 0x04CE.
    #[serde(rename = "tile_04ce")]
    Tile04CE,
    /// 0x04D1.
    #[serde(rename = "tile_04d1")]
    Tile04D1,
    /// 0x04D3.
    #[serde(rename = "tile_04d3")]
    Tile04D3,
    /// 0x04DA.
    #[serde(rename = "tile_04da")]
    Tile04DA,
    /// 0x04DB.
    #[serde(rename = "tile_04db")]
    Tile04DB,
    /// 0x04DD.
    #[serde(rename = "tile_04dd")]
    Tile04DD,
    /// 0x04DE.
    #[serde(rename = "tile_04de")]
    Tile04DE,
    /// 0x04DF.
    #[serde(rename = "tile_04df")]
    Tile04DF,
    /// 0x04E0.
    #[serde(rename = "tile_04e0")]
    Tile04E0,
    /// 0x04E1.
    #[serde(rename = "tile_04e1")]
    Tile04E1,
    /// 0x04E2.
    #[serde(rename = "tile_04e2")]
    Tile04E2,
    /// 0x04E3.
    #[serde(rename = "tile_04e3")]
    Tile04E3,
    /// 0x0738, 0x0741.
    #[serde(rename = "tile_0738")]
    Tile0738,
    /// 0x0739.
    #[serde(rename = "tile_0739")]
    Tile0739,
    /// 0x073A.
    #[serde(rename = "tile_073a")]
    Tile073A,
    /// 0x073B.
    #[serde(rename = "tile_073b")]
    Tile073B,
    /// 0x073C.
    #[serde(rename = "tile_073c")]
    Tile073C,
    /// 0x073D.
    #[serde(rename = "tile_073d")]
    Tile073D,
    /// 0x073E.
    #[serde(rename = "tile_073e")]
    Tile073E,
    /// 0x073F.
    #[serde(rename = "tile_073f")]
    Tile073F,
    /// 0x0740.
    #[serde(rename = "tile_0740")]
    Tile0740,
    /// 0x0746.
    #[serde(rename = "tile_0746")]
    Tile0746,
    /// 0x0747.
    #[serde(rename = "tile_0747")]
    Tile0747,
    /// 0x0748.
    #[serde(rename = "tile_0748")]
    Tile0748,
    /// 0x0749.
    #[serde(rename = "tile_0749")]
    Tile0749,
    /// 0x074A.
    #[serde(rename = "tile_074a")]
    Tile074A,
    /// 0x074B.
    #[serde(rename = "tile_074b")]
    Tile074B,
    /// 0x074C.
    #[serde(rename = "tile_074c")]
    Tile074C,
    /// 0x074D.
    #[serde(rename = "tile_074d")]
    Tile074D,
    /// 0x074E.
    #[serde(rename = "tile_074e")]
    Tile074E,
    /// 0x074F.
    #[serde(rename = "tile_074f")]
    Tile074F,
}

impl Plan {
    /// The kind whose rows may name this plan.
    pub(super) const fn kind(self) -> Kind {
        match self {
            Self::Stands | Self::Tiedown => Kind::Apron,
            Self::Spur35Minus | Self::Spur20Plus => Kind::Spur,
            Self::Windsock => Kind::WindsockCircle,
            _ => Kind::Airfield,
        }
    }
}

/// One piece of an airfield layout, in 48ths of a side: a rectangle in palette `index`, a
/// runway, threshold keys, a polygon (a diamond, octagon or band cut into quads), a `none@`
/// cut back to bare ground, or designator text stretched to its rectangle.
#[derive(Clone, Copy)]
enum Piece {
    Rect(u8, [u8; 4]),
    Runway([u8; 4]),
    Keys([u8; 4]),
    Polygon(u8, &'static [[f32; 2]]),
    Cut(&'static [[f32; 2]]),
    Text(u8, &'static str, u8, [u8; 4]),
}

/// Two parallel runways between taxiway strips (0x04DC).
const PARALLEL_RUNWAYS: &[Piece] = &[
    Piece::Rect(38, [0, 0, 6, 48]),
    Piece::Rect(38, [42, 0, 48, 48]),
    Piece::Runway([8, 0, 19, 48]),
    Piece::Runway([29, 0, 40, 48]),
];

/// The `26` designator filling its tile (0x0742).
const DESIGNATOR_26: &[Piece] = &[Piece::Text(52, "26", 2, [0, 0, 48, 48])];

/// `flat:air:grey@2-4,0-5:grey@2-48,1-4:grey@2-48,6-8:grey@2-4,41-48:grey@2-48,43-46:apron@34-48,10-41:roof@45-48,20-29:roof@28-36,19-30:pale@v37,16,2,2:pale@v44,16,2,2:pale@v37,35,2,2:pale@v44,35,2,2:field@40-43,20-22:field@40-43,28-30:slate@v41,25,2,2:olive@v2,24,2,8` (0x4b7).
const TILE04B7: &[Piece] = &[
    Piece::Rect(38, [2, 0, 4, 5]),
    Piece::Rect(38, [2, 1, 48, 4]),
    Piece::Rect(38, [2, 6, 48, 8]),
    Piece::Rect(38, [2, 41, 4, 48]),
    Piece::Rect(38, [2, 43, 48, 46]),
    Piece::Rect(39, [34, 10, 48, 41]),
    Piece::Rect(45, [45, 20, 48, 29]),
    Piece::Rect(45, [28, 19, 36, 30]),
    Piece::Polygon(
        48,
        &[[35.0, 16.0], [37.0, 14.0], [39.0, 16.0], [37.0, 18.0]],
    ),
    Piece::Polygon(
        48,
        &[[42.0, 16.0], [44.0, 14.0], [46.0, 16.0], [44.0, 18.0]],
    ),
    Piece::Polygon(
        48,
        &[[35.0, 35.0], [37.0, 33.0], [39.0, 35.0], [37.0, 37.0]],
    ),
    Piece::Polygon(
        48,
        &[[42.0, 35.0], [44.0, 33.0], [46.0, 35.0], [44.0, 37.0]],
    ),
    Piece::Rect(194, [40, 20, 43, 22]),
    Piece::Rect(194, [40, 28, 43, 30]),
    Piece::Polygon(
        153,
        &[[39.0, 25.0], [41.0, 23.0], [43.0, 25.0], [41.0, 27.0]],
    ),
    Piece::Polygon(178, &[[0.0, 24.0], [2.0, 16.0], [4.0, 24.0], [2.0, 32.0]]),
];

/// `flat:air:grey@0-48,0-3:grey@0-48,5-8:apron@0-10,9-31:pale@v3,13,2,2:pale@v7,13,2,2:roof@10-15,9-19:pale@11-14,18-26:grey@0-24,46-48` (0x4b8).
const TILE04B8: &[Piece] = &[
    Piece::Rect(38, [0, 0, 48, 3]),
    Piece::Rect(38, [0, 5, 48, 8]),
    Piece::Rect(39, [0, 9, 10, 31]),
    Piece::Polygon(48, &[[1.0, 13.0], [3.0, 11.0], [5.0, 13.0], [3.0, 15.0]]),
    Piece::Polygon(48, &[[5.0, 13.0], [7.0, 11.0], [9.0, 13.0], [7.0, 15.0]]),
    Piece::Rect(45, [10, 9, 15, 19]),
    Piece::Rect(48, [11, 18, 14, 26]),
    Piece::Rect(38, [0, 46, 24, 48]),
];

/// `flat:air:grey@0-48,0-6:grey@0-48,42-48:grey@46-48,0-48:runway@0-48,8-19:runway@0-48,29-40` (0x4bb, 0x4bc).
const TILE04BB: &[Piece] = &[
    Piece::Rect(38, [0, 0, 48, 6]),
    Piece::Rect(38, [0, 42, 48, 48]),
    Piece::Rect(38, [46, 0, 48, 48]),
    Piece::Runway([0, 8, 48, 19]),
    Piece::Runway([0, 29, 48, 40]),
];

/// `flat:air:grey@0-48,0-6:grey@0-48,42-48:runway@0-48,8-19:runway@0-48,29-40` (0x4bf).
const TILE04BF: &[Piece] = &[
    Piece::Rect(38, [0, 0, 48, 6]),
    Piece::Rect(38, [0, 42, 48, 48]),
    Piece::Runway([0, 8, 48, 19]),
    Piece::Runway([0, 29, 48, 40]),
];

/// `flat:air:apron@0-48,32-48:grey@0-48,0-4:grey@0-48,28-32:grey@13,10-33,22~6:runway@0-48,5-13:runway@0-48,19-26:pale@o7-17,38-48:pale@o31-41,38-48` (0x4c0).
const TILE04C0: &[Piece] = &[
    Piece::Rect(39, [0, 32, 48, 48]),
    Piece::Rect(38, [0, 0, 48, 4]),
    Piece::Rect(38, [0, 28, 48, 32]),
    Piece::Polygon(
        38,
        &[
            [11.457, 12.572],
            [31.457, 24.572],
            [34.543, 19.428],
            [14.543, 7.428],
        ],
    ),
    Piece::Runway([0, 5, 48, 13]),
    Piece::Runway([0, 19, 48, 26]),
    Piece::Polygon(
        48,
        &[
            [10.0, 38.0],
            [14.0, 38.0],
            [17.0, 41.0],
            [17.0, 45.0],
            [14.0, 48.0],
            [10.0, 48.0],
            [7.0, 45.0],
            [7.0, 41.0],
        ],
    ),
    Piece::Polygon(
        48,
        &[
            [34.0, 38.0],
            [38.0, 38.0],
            [41.0, 41.0],
            [41.0, 45.0],
            [38.0, 48.0],
            [34.0, 48.0],
            [31.0, 45.0],
            [31.0, 41.0],
        ],
    ),
];

/// `flat:air:grey@0-48,0-6:grey@0-48,42-48:grey@0-3,19-29:grey@9,20-17,28~2:grey@17,20-9,28~2:runway@0-48,8-19:runway@0-48,29-40` (0x4c6).
const TILE04C6: &[Piece] = &[
    Piece::Rect(38, [0, 0, 48, 6]),
    Piece::Rect(38, [0, 42, 48, 48]),
    Piece::Rect(38, [0, 19, 3, 29]),
    Piece::Polygon(
        38,
        &[
            [8.293, 20.707],
            [16.293, 28.707],
            [17.707, 27.293],
            [9.707, 19.293],
        ],
    ),
    Piece::Polygon(
        38,
        &[
            [16.293, 19.293],
            [8.293, 27.293],
            [9.707, 28.707],
            [17.707, 20.707],
        ],
    ),
    Piece::Runway([0, 8, 48, 19]),
    Piece::Runway([0, 29, 48, 40]),
];

/// `flat:air:grey@0-48,0-7:grey@0-48,41-48:grey@45-48,0-48:runway@0-48,18-30` (0x4c7).
const TILE04C7: &[Piece] = &[
    Piece::Rect(38, [0, 0, 48, 7]),
    Piece::Rect(38, [0, 41, 48, 48]),
    Piece::Rect(38, [45, 0, 48, 48]),
    Piece::Runway([0, 18, 48, 30]),
];

/// `flat:air:grey@0-1,0-48:grey@3-5,0-48:grey@7-8,0-48:grey@0-8,46-48:grey@37-38,0-48:grey@39-42,0-48:grey@44-46,0-48:grey@47-48,0-48` (0x4c8).
const TILE04C8: &[Piece] = &[
    Piece::Rect(38, [0, 0, 1, 48]),
    Piece::Rect(38, [3, 0, 5, 48]),
    Piece::Rect(38, [7, 0, 8, 48]),
    Piece::Rect(38, [0, 46, 8, 48]),
    Piece::Rect(38, [37, 0, 38, 48]),
    Piece::Rect(38, [39, 0, 42, 48]),
    Piece::Rect(38, [44, 0, 46, 48]),
    Piece::Rect(38, [47, 0, 48, 48]),
];

/// `flat:air:grey@0-48,0-7:grey@0-48,41-48:runway@0-48,18-30` (0x4c9).
const TILE04C9: &[Piece] = &[
    Piece::Rect(38, [0, 0, 48, 7]),
    Piece::Rect(38, [0, 41, 48, 48]),
    Piece::Runway([0, 18, 48, 30]),
];

/// `flat:air:grey@0-1,0-48:grey@3-5,0-48:grey@7-8,0-48:grey@37-38,0-48:grey@39-42,0-48:grey@44-46,0-48:grey@47-48,0-48:apron@18-37,0-48:none@19-28,18-44:none@18-20,44-48:none@28-30,40-48:roof@22-28,30-42:pale@v34,13,3,5:pale@v34,35,3,5` (0x4ca).
const TILE04CA: &[Piece] = &[
    Piece::Rect(38, [0, 0, 1, 48]),
    Piece::Rect(38, [3, 0, 5, 48]),
    Piece::Rect(38, [7, 0, 8, 48]),
    Piece::Rect(38, [37, 0, 38, 48]),
    Piece::Rect(38, [39, 0, 42, 48]),
    Piece::Rect(38, [44, 0, 46, 48]),
    Piece::Rect(38, [47, 0, 48, 48]),
    Piece::Rect(39, [18, 0, 37, 48]),
    Piece::Cut(&[[19.0, 18.0], [28.0, 18.0], [28.0, 44.0], [19.0, 44.0]]),
    Piece::Cut(&[[18.0, 44.0], [20.0, 44.0], [20.0, 48.0], [18.0, 48.0]]),
    Piece::Cut(&[[28.0, 40.0], [30.0, 40.0], [30.0, 48.0], [28.0, 48.0]]),
    Piece::Rect(45, [22, 30, 28, 42]),
    Piece::Polygon(48, &[[31.0, 13.0], [34.0, 8.0], [37.0, 13.0], [34.0, 18.0]]),
    Piece::Polygon(
        48,
        &[[31.0, 35.0], [34.0, 30.0], [37.0, 35.0], [34.0, 40.0]],
    ),
];

/// `flat:air:grey@0-1,0-48:grey@3-5,0-48:grey@7-8,0-48:grey@37-38,0-48:grey@39-42,0-48:grey@44-46,0-48:grey@47-48,0-48:apron@18-30,0-48:none@19-29,0-25` (0x4cb).
const TILE04CB: &[Piece] = &[
    Piece::Rect(38, [0, 0, 1, 48]),
    Piece::Rect(38, [3, 0, 5, 48]),
    Piece::Rect(38, [7, 0, 8, 48]),
    Piece::Rect(38, [37, 0, 38, 48]),
    Piece::Rect(38, [39, 0, 42, 48]),
    Piece::Rect(38, [44, 0, 46, 48]),
    Piece::Rect(38, [47, 0, 48, 48]),
    Piece::Rect(39, [18, 0, 30, 48]),
    Piece::Cut(&[[19.0, 0.0], [29.0, 0.0], [29.0, 25.0], [19.0, 25.0]]),
];

/// `flat:air:apron@0-48,0-22:grey@0-48,22-48:none@0-48,26-32:none@0-48,38-44:grey@6,32-12,26~2:grey@36,26-42,32~2:grey@14,38-20,44~2:grey@28,44-34,38~2:runway@0-48,32-38:none@5-43,19-21:pale@o7-17,0-10:pale@o31-41,0-10` (0x4cc).
const TILE04CC: &[Piece] = &[
    Piece::Rect(39, [0, 0, 48, 22]),
    Piece::Rect(38, [0, 22, 48, 48]),
    Piece::Cut(&[[0.0, 26.0], [48.0, 26.0], [48.0, 32.0], [0.0, 32.0]]),
    Piece::Cut(&[[0.0, 38.0], [48.0, 38.0], [48.0, 44.0], [0.0, 44.0]]),
    Piece::Polygon(
        38,
        &[
            [6.707, 32.707],
            [12.707, 26.707],
            [11.293, 25.293],
            [5.293, 31.293],
        ],
    ),
    Piece::Polygon(
        38,
        &[
            [35.293, 26.707],
            [41.293, 32.707],
            [42.707, 31.293],
            [36.707, 25.293],
        ],
    ),
    Piece::Polygon(
        38,
        &[
            [13.293, 38.707],
            [19.293, 44.707],
            [20.707, 43.293],
            [14.707, 37.293],
        ],
    ),
    Piece::Polygon(
        38,
        &[
            [28.707, 44.707],
            [34.707, 38.707],
            [33.293, 37.293],
            [27.293, 43.293],
        ],
    ),
    Piece::Runway([0, 32, 48, 38]),
    Piece::Cut(&[[5.0, 19.0], [43.0, 19.0], [43.0, 21.0], [5.0, 21.0]]),
    Piece::Polygon(
        48,
        &[
            [10.0, 0.0],
            [14.0, 0.0],
            [17.0, 3.0],
            [17.0, 7.0],
            [14.0, 10.0],
            [10.0, 10.0],
            [7.0, 7.0],
            [7.0, 3.0],
        ],
    ),
    Piece::Polygon(
        48,
        &[
            [34.0, 0.0],
            [38.0, 0.0],
            [41.0, 3.0],
            [41.0, 7.0],
            [38.0, 10.0],
            [34.0, 10.0],
            [31.0, 7.0],
            [31.0, 3.0],
        ],
    ),
];

/// `flat:air:grey@0-1,0-48:grey@3-5,0-48:grey@7-8,0-48:grey@37-38,0-48:grey@39-42,0-48:grey@44-46,0-48:grey@47-48,0-48:apron@8-37,0-48:pale@20-28,0-12:pale@20-28,36-48:pale@v14,13,3,5:pale@v14,35,3,5:pale@v34,13,3,5:pale@v34,35,3,5:field@16-19,19-30:field@29-32,19-30:slate@v24,24,3,6` (0x4cd).
const TILE04CD: &[Piece] = &[
    Piece::Rect(38, [0, 0, 1, 48]),
    Piece::Rect(38, [3, 0, 5, 48]),
    Piece::Rect(38, [7, 0, 8, 48]),
    Piece::Rect(38, [37, 0, 38, 48]),
    Piece::Rect(38, [39, 0, 42, 48]),
    Piece::Rect(38, [44, 0, 46, 48]),
    Piece::Rect(38, [47, 0, 48, 48]),
    Piece::Rect(39, [8, 0, 37, 48]),
    Piece::Rect(48, [20, 0, 28, 12]),
    Piece::Rect(48, [20, 36, 28, 48]),
    Piece::Polygon(48, &[[11.0, 13.0], [14.0, 8.0], [17.0, 13.0], [14.0, 18.0]]),
    Piece::Polygon(
        48,
        &[[11.0, 35.0], [14.0, 30.0], [17.0, 35.0], [14.0, 40.0]],
    ),
    Piece::Polygon(48, &[[31.0, 13.0], [34.0, 8.0], [37.0, 13.0], [34.0, 18.0]]),
    Piece::Polygon(
        48,
        &[[31.0, 35.0], [34.0, 30.0], [37.0, 35.0], [34.0, 40.0]],
    ),
    Piece::Rect(194, [16, 19, 19, 30]),
    Piece::Rect(194, [29, 19, 32, 30]),
    Piece::Polygon(
        153,
        &[[21.0, 24.0], [24.0, 18.0], [27.0, 24.0], [24.0, 30.0]],
    ),
];

/// `flat:air:grey@0-48,0-7:grey@0-48,41-48:grey@0-4,0-48:runway@0-48,18-30` (0x4ce).
const TILE04CE: &[Piece] = &[
    Piece::Rect(38, [0, 0, 48, 7]),
    Piece::Rect(38, [0, 41, 48, 48]),
    Piece::Rect(38, [0, 0, 4, 48]),
    Piece::Runway([0, 18, 48, 30]),
];

/// `flat:air:apron@0-48,0-48:none@0-31,4-44:pale@34-45,6-22:pale@34-45,26-42` (0x4d1).
const TILE04D1: &[Piece] = &[
    Piece::Rect(39, [0, 0, 48, 48]),
    Piece::Cut(&[[0.0, 4.0], [31.0, 4.0], [31.0, 44.0], [0.0, 44.0]]),
    Piece::Rect(48, [34, 6, 45, 22]),
    Piece::Rect(48, [34, 26, 45, 42]),
];

/// `flat:air:khaki@v42,10,6,12:khaki@v42,38,6,12:grey@39-45,0-48:apron@0-48,22-23:apron@0-48,25-26` (0x4d3).
const TILE04D3: &[Piece] = &[
    Piece::Polygon(
        177,
        &[[36.0, 10.0], [42.0, -2.0], [48.0, 10.0], [42.0, 22.0]],
    ),
    Piece::Polygon(
        177,
        &[[36.0, 38.0], [42.0, 26.0], [48.0, 38.0], [42.0, 50.0]],
    ),
    Piece::Rect(38, [39, 0, 45, 48]),
    Piece::Rect(39, [0, 22, 48, 23]),
    Piece::Rect(39, [0, 25, 48, 26]),
];

/// `flat:air:grey@0-48,45-48:grey@0-6,0-48:grey@42-48,0-48:runway@8-19,0-16:grey@8-19,16-48:keys@8-19,25-30:runway@29-40,0-16:grey@29-40,16-48:keys@29-40,25-30` (0x4da).
const TILE04DA: &[Piece] = &[
    Piece::Rect(38, [0, 45, 48, 48]),
    Piece::Rect(38, [0, 0, 6, 48]),
    Piece::Rect(38, [42, 0, 48, 48]),
    Piece::Runway([8, 0, 19, 16]),
    Piece::Rect(38, [8, 16, 19, 48]),
    Piece::Keys([8, 25, 19, 30]),
    Piece::Runway([29, 0, 40, 16]),
    Piece::Rect(38, [29, 16, 40, 48]),
    Piece::Keys([29, 25, 40, 30]),
];

/// `flat:air:grey@0-48,0-11:grey@0-7,0-48:grey@18-30,0-48:grey@41-48,0-48:keys@18-30,18-22` (0x4db).
const TILE04DB: &[Piece] = &[
    Piece::Rect(38, [0, 0, 48, 11]),
    Piece::Rect(38, [0, 0, 7, 48]),
    Piece::Rect(38, [18, 0, 30, 48]),
    Piece::Rect(38, [41, 0, 48, 48]),
    Piece::Keys([18, 18, 30, 22]),
];

/// `flat:air:grey@0-6,0-48:grey@42-48,0-48:apron@6-8,0-5:runway@8-19,0-48:runway@29-40,0-48` (0x4dd).
const TILE04DD: &[Piece] = &[
    Piece::Rect(38, [0, 0, 6, 48]),
    Piece::Rect(38, [42, 0, 48, 48]),
    Piece::Rect(39, [6, 0, 8, 5]),
    Piece::Runway([8, 0, 19, 48]),
    Piece::Runway([29, 0, 40, 48]),
];

/// `flat:air:grey@0-6,0-48:grey@42-48,0-48:apron@6-8,44-48:grey@14,38-34,20~7:runway@8-19,0-48:runway@29-40,0-48` (0x4de).
const TILE04DE: &[Piece] = &[
    Piece::Rect(38, [0, 0, 6, 48]),
    Piece::Rect(38, [42, 0, 48, 48]),
    Piece::Rect(39, [6, 44, 8, 48]),
    Piece::Polygon(
        38,
        &[
            [16.341, 40.602],
            [36.341, 22.602],
            [31.659, 17.398],
            [11.659, 35.398],
        ],
    ),
    Piece::Runway([8, 0, 19, 48]),
    Piece::Runway([29, 0, 40, 48]),
];

/// `flat:air:grey@0-6,0-48:grey@42-48,0-48:grey@8-40,0-4:grey@19,10-29,30~4:grey@29,10-19,30~4:grey@8-19,0-48:keys@8-19,18-22:grey@29-40,0-48:keys@29-40,18-22` (0x4df).
const TILE04DF: &[Piece] = &[
    Piece::Rect(38, [0, 0, 6, 48]),
    Piece::Rect(38, [42, 0, 48, 48]),
    Piece::Rect(38, [8, 0, 40, 4]),
    Piece::Polygon(
        38,
        &[
            [17.211, 10.894],
            [27.211, 30.894],
            [30.789, 29.106],
            [20.789, 9.106],
        ],
    ),
    Piece::Polygon(
        38,
        &[
            [27.211, 9.106],
            [17.211, 29.106],
            [20.789, 30.894],
            [30.789, 10.894],
        ],
    ),
    Piece::Rect(38, [8, 0, 19, 48]),
    Piece::Keys([8, 18, 19, 22]),
    Piece::Rect(38, [29, 0, 40, 48]),
    Piece::Keys([29, 18, 40, 22]),
];

/// `flat:air:grey@0-48,44-48:grey@0-7,0-48:grey@41-48,0-48:runway@18-30,0-16:grey@18-30,16-48:keys@18-30,25-30` (0x4e0).
const TILE04E0: &[Piece] = &[
    Piece::Rect(38, [0, 44, 48, 48]),
    Piece::Rect(38, [0, 0, 7, 48]),
    Piece::Rect(38, [41, 0, 48, 48]),
    Piece::Runway([18, 0, 30, 16]),
    Piece::Rect(38, [18, 16, 30, 48]),
    Piece::Keys([18, 25, 30, 30]),
];

/// `flat:air:grey@0-7,0-48:grey@41-48,0-48:runway@18-30,0-48` (0x4e1).
const TILE04E1: &[Piece] = &[
    Piece::Rect(38, [0, 0, 7, 48]),
    Piece::Rect(38, [41, 0, 48, 48]),
    Piece::Runway([18, 0, 30, 48]),
];

/// `flat:air:apron@41-48,0-48:apron@39-48,40-48:grey@33-39,0-48:grey@0-6,0-48:grey@3,2-17,20~5:grey@23,25-35,46~6:runway@15-24,0-48` (0x4e2).
const TILE04E2: &[Piece] = &[
    Piece::Rect(39, [41, 0, 48, 48]),
    Piece::Rect(39, [39, 40, 48, 48]),
    Piece::Rect(38, [33, 0, 39, 48]),
    Piece::Rect(38, [0, 0, 6, 48]),
    Piece::Polygon(
        38,
        &[
            [1.027, 3.535],
            [15.027, 21.535],
            [18.973, 18.465],
            [4.973, 0.465],
        ],
    ),
    Piece::Polygon(
        38,
        &[
            [20.395, 26.488],
            [32.395, 47.488],
            [37.605, 44.512],
            [25.605, 23.512],
        ],
    ),
    Piece::Runway([15, 0, 24, 48]),
];

/// `flat:air:apron@41-48,0-48:apron@39-41,0-8:grey@33-39,0-48:grey@0-6,0-48:grey@3,46-17,28~5:grey@22,20-36,4~6:runway@15-24,0-48` (0x4e3).
const TILE04E3: &[Piece] = &[
    Piece::Rect(39, [41, 0, 48, 48]),
    Piece::Rect(39, [39, 0, 41, 8]),
    Piece::Rect(38, [33, 0, 39, 48]),
    Piece::Rect(38, [0, 0, 6, 48]),
    Piece::Polygon(
        38,
        &[
            [4.973, 47.535],
            [18.973, 29.535],
            [15.027, 26.465],
            [1.027, 44.465],
        ],
    ),
    Piece::Polygon(
        38,
        &[
            [24.258, 21.976],
            [38.258, 5.976],
            [33.742, 2.024],
            [19.742, 18.024],
        ],
    ),
    Piece::Runway([15, 0, 24, 48]),
];

/// `flat:air:grey@3-43,13-16:grey@19-43,33-36:grey@5-44,40-41:grey@43-44,3-41:grey@38-39,13-41:grey@4-5,13-46:apron@9-28,0-13:apron@32-36,0-13:apron@33-36,41-48:roof@10-11,0-9*3+2:roof@17-19,0-9:roof@22-23,3-10:roof@25-26,2-9*2+2:roof@34-35,3-12:roof@44-45,0-12:red@33-35,42-48:roof@2-3,6-12:roof@3-4,42-48*2+2:runway@0-48,19-26` (0x738, 0x741).
const TILE0738: &[Piece] = &[
    Piece::Rect(38, [3, 13, 43, 16]),
    Piece::Rect(38, [19, 33, 43, 36]),
    Piece::Rect(38, [5, 40, 44, 41]),
    Piece::Rect(38, [43, 3, 44, 41]),
    Piece::Rect(38, [38, 13, 39, 41]),
    Piece::Rect(38, [4, 13, 5, 46]),
    Piece::Rect(39, [9, 0, 28, 13]),
    Piece::Rect(39, [32, 0, 36, 13]),
    Piece::Rect(39, [33, 41, 36, 48]),
    Piece::Rect(45, [10, 0, 11, 9]),
    Piece::Rect(45, [12, 0, 13, 9]),
    Piece::Rect(45, [14, 0, 15, 9]),
    Piece::Rect(45, [17, 0, 19, 9]),
    Piece::Rect(45, [22, 3, 23, 10]),
    Piece::Rect(45, [25, 2, 26, 9]),
    Piece::Rect(45, [27, 2, 28, 9]),
    Piece::Rect(45, [34, 3, 35, 12]),
    Piece::Rect(45, [44, 0, 45, 12]),
    Piece::Rect(22, [33, 42, 35, 48]),
    Piece::Rect(45, [2, 6, 3, 12]),
    Piece::Rect(45, [3, 42, 4, 48]),
    Piece::Rect(45, [5, 42, 6, 48]),
    Piece::Runway([0, 19, 48, 26]),
];

/// `flat:air:grey@0-39,13-16:grey@0-38,33-36:grey@0-40,40-41:grey@39-40,3-41:grey@37-38,33-41:grey@28-29,13-41:apron@15-23,0-13:apron@0-8,0-13:apron@17-23,41-48:roof@19-21,3-12:roof@1-3,2-9*2+3:roof@40-42,0-12:red@17-20,42-48:red@21-22,45-48:runway@0-48,19-26` (0x739).
const TILE0739: &[Piece] = &[
    Piece::Rect(38, [0, 13, 39, 16]),
    Piece::Rect(38, [0, 33, 38, 36]),
    Piece::Rect(38, [0, 40, 40, 41]),
    Piece::Rect(38, [39, 3, 40, 41]),
    Piece::Rect(38, [37, 33, 38, 41]),
    Piece::Rect(38, [28, 13, 29, 41]),
    Piece::Rect(39, [15, 0, 23, 13]),
    Piece::Rect(39, [0, 0, 8, 13]),
    Piece::Rect(39, [17, 41, 23, 48]),
    Piece::Rect(45, [19, 3, 21, 12]),
    Piece::Rect(45, [1, 2, 3, 9]),
    Piece::Rect(45, [4, 2, 6, 9]),
    Piece::Rect(45, [40, 0, 42, 12]),
    Piece::Rect(22, [17, 42, 20, 48]),
    Piece::Rect(22, [21, 45, 22, 48]),
    Piece::Runway([0, 19, 48, 26]),
];

/// `flat:air:grey@23-26,4-48:grey@0-22,15-19:grey@0-19,38-42:grey@0-25,46-48:grey@17-19,38-48:roof@25-31,0-14:runway@0-48,22-31` (0x73a).
const TILE073A: &[Piece] = &[
    Piece::Rect(38, [23, 4, 26, 48]),
    Piece::Rect(38, [0, 15, 22, 19]),
    Piece::Rect(38, [0, 38, 19, 42]),
    Piece::Rect(38, [0, 46, 25, 48]),
    Piece::Rect(38, [17, 38, 19, 48]),
    Piece::Rect(45, [25, 0, 31, 14]),
    Piece::Runway([0, 22, 48, 31]),
];

/// `flat:air:apron@0-24,0-13:roof@12-16,3-12:grey@0-48,13-16:grey@0-48,33-36:grey@0-48,40-41:grey@41-43,13-41:apron@6-23,41-48:red@6-15,42-48:red@16-20,45-48:runway@0-48,19-26` (0x73b).
const TILE073B: &[Piece] = &[
    Piece::Rect(39, [0, 0, 24, 13]),
    Piece::Rect(45, [12, 3, 16, 12]),
    Piece::Rect(38, [0, 13, 48, 16]),
    Piece::Rect(38, [0, 33, 48, 36]),
    Piece::Rect(38, [0, 40, 48, 41]),
    Piece::Rect(38, [41, 13, 43, 41]),
    Piece::Rect(39, [6, 41, 23, 48]),
    Piece::Rect(22, [6, 42, 15, 48]),
    Piece::Rect(22, [16, 45, 20, 48]),
    Piece::Runway([0, 19, 48, 26]),
];

/// `flat:air:apron@0-24,0-15:roof@3-8,2-11:roof@13-18,2-11:grey@0-48,15-19:grey@0-48,38-42:grey@0-48,46-48:runway@0-48,22-31` (0x73c).
const TILE073C: &[Piece] = &[
    Piece::Rect(39, [0, 0, 24, 15]),
    Piece::Rect(45, [3, 2, 8, 11]),
    Piece::Rect(45, [13, 2, 18, 11]),
    Piece::Rect(38, [0, 15, 48, 19]),
    Piece::Rect(38, [0, 38, 48, 42]),
    Piece::Rect(38, [0, 46, 48, 48]),
    Piece::Runway([0, 22, 48, 31]),
];

/// `flat:air:grey@8-48,13-16:grey@39-48,33-36:grey@40-41,36-39:grey@10-48,40-41:grey@8-9,7-13:grey@9-10,13-46:apron@18-48,0-13:roof@20-23,0-9*3+4:roof@34-38,0-9:roof@46-47,3-10:roof@6-8,6-12:roof@7-9,42-48*2+3:runway@0-48,19-26` (0x73d).
const TILE073D: &[Piece] = &[
    Piece::Rect(38, [8, 13, 48, 16]),
    Piece::Rect(38, [39, 33, 48, 36]),
    Piece::Rect(38, [40, 36, 41, 39]),
    Piece::Rect(38, [10, 40, 48, 41]),
    Piece::Rect(38, [8, 7, 9, 13]),
    Piece::Rect(38, [9, 13, 10, 46]),
    Piece::Rect(39, [18, 0, 48, 13]),
    Piece::Rect(45, [20, 0, 23, 9]),
    Piece::Rect(45, [24, 0, 27, 9]),
    Piece::Rect(45, [28, 0, 31, 9]),
    Piece::Rect(45, [34, 0, 38, 9]),
    Piece::Rect(45, [46, 3, 47, 10]),
    Piece::Rect(45, [6, 6, 8, 12]),
    Piece::Rect(45, [7, 42, 9, 48]),
    Piece::Rect(45, [10, 42, 12, 48]),
    Piece::Runway([0, 19, 48, 26]),
];

/// `flat:air:apron@0-48,0-15:roof@3-15,0-11:roof@40-45,3-12:grey@0-48,15-19:grey@19-48,38-42:grey@23-25,42-46:grey@0-48,46-48:runway@0-48,22-31` (0x73e).
const TILE073E: &[Piece] = &[
    Piece::Rect(39, [0, 0, 48, 15]),
    Piece::Rect(45, [3, 0, 15, 11]),
    Piece::Rect(45, [40, 3, 45, 12]),
    Piece::Rect(38, [0, 15, 48, 19]),
    Piece::Rect(38, [19, 38, 48, 42]),
    Piece::Rect(38, [23, 42, 25, 46]),
    Piece::Rect(38, [0, 46, 48, 48]),
    Piece::Runway([0, 22, 48, 31]),
];

/// `flat:air:apron@0-48,0-15:roof@6-18,0-11:roof@21-33,0-11:roof@36-48,0-11:grey@0-48,15-19:grey@0-48,46-48:runway@0-48,22-31` (0x73f).
const TILE073F: &[Piece] = &[
    Piece::Rect(39, [0, 0, 48, 15]),
    Piece::Rect(45, [6, 0, 18, 11]),
    Piece::Rect(45, [21, 0, 33, 11]),
    Piece::Rect(45, [36, 0, 48, 11]),
    Piece::Rect(38, [0, 15, 48, 19]),
    Piece::Rect(38, [0, 46, 48, 48]),
    Piece::Runway([0, 22, 48, 31]),
];

/// `flat:air:grey@20-23,1-8:grey@20-48,8-12:grey@25-28,8-46:grey@28-48,38-40:roof@15-20,0-7:roof@20-25,41-48:roof@28-33,41-48:runway@0-48,14-23` (0x740).
const TILE0740: &[Piece] = &[
    Piece::Rect(38, [20, 1, 23, 8]),
    Piece::Rect(38, [20, 8, 48, 12]),
    Piece::Rect(38, [25, 8, 28, 46]),
    Piece::Rect(38, [28, 38, 48, 40]),
    Piece::Rect(45, [15, 0, 20, 7]),
    Piece::Rect(45, [20, 41, 25, 48]),
    Piece::Rect(45, [28, 41, 33, 48]),
    Piece::Runway([0, 14, 48, 23]),
];

/// `flat:air:paint@t8.L/3/0-48,0-48` (0x746).
const TILE0746: &[Piece] = &[Piece::Text(52, "8.L", 3, [0, 0, 48, 48])];

/// `flat:air:paint@t8.R/3/0-48,0-48` (0x747).
const TILE0747: &[Piece] = &[Piece::Text(52, "8.R", 3, [0, 0, 48, 48])];

/// `flat:air:grey@0-48,2-7:grey@0-33,0-2:grey@18-27,0-48` (0x748).
const TILE0748: &[Piece] = &[
    Piece::Rect(38, [0, 2, 48, 7]),
    Piece::Rect(38, [0, 0, 33, 2]),
    Piece::Rect(38, [18, 0, 27, 48]),
];

/// `flat:air:grey@0-3,0-48:runway@8-15,0-18:grey@8-15,18-42:keys@8-15,25-30:grey@43-48,0-48:runway@25-39,0-16:grey@25-39,16-48:keys@25-39,25-30` (0x749).
const TILE0749: &[Piece] = &[
    Piece::Rect(38, [0, 0, 3, 48]),
    Piece::Runway([8, 0, 15, 18]),
    Piece::Rect(38, [8, 18, 15, 42]),
    Piece::Keys([8, 25, 15, 30]),
    Piece::Rect(38, [43, 0, 48, 48]),
    Piece::Runway([25, 0, 39, 16]),
    Piece::Rect(38, [25, 16, 39, 48]),
    Piece::Keys([25, 25, 39, 30]),
];

/// `flat:air:grey@0-3,0-48:runway@8-15,0-48:grey@43-48,0-48:grey@0-48,34-39:runway@25-39,0-48` (0x74a).
const TILE074A: &[Piece] = &[
    Piece::Rect(38, [0, 0, 3, 48]),
    Piece::Runway([8, 0, 15, 48]),
    Piece::Rect(38, [43, 0, 48, 48]),
    Piece::Rect(38, [0, 34, 48, 39]),
    Piece::Runway([25, 0, 39, 48]),
];

/// `flat:air:grey@0-3,0-48:runway@8-15,0-18:grey@8-15,18-48:grey@43-48,0-48:runway@25-39,0-16:grey@25-39,16-48` (0x74b).
const TILE074B: &[Piece] = &[
    Piece::Rect(38, [0, 0, 3, 48]),
    Piece::Runway([8, 0, 15, 18]),
    Piece::Rect(38, [8, 18, 15, 48]),
    Piece::Rect(38, [43, 0, 48, 48]),
    Piece::Runway([25, 0, 39, 16]),
    Piece::Rect(38, [25, 16, 39, 48]),
];

/// `flat:air:grey@0-3,0-48:grey@43-48,0-48:grey@3-15,45-48:grey@8-15,36-48:keys@9-14,45-48:runway@25-39,0-48` (0x74c).
const TILE074C: &[Piece] = &[
    Piece::Rect(38, [0, 0, 3, 48]),
    Piece::Rect(38, [43, 0, 48, 48]),
    Piece::Rect(38, [3, 45, 15, 48]),
    Piece::Rect(38, [8, 36, 15, 48]),
    Piece::Keys([9, 45, 14, 48]),
    Piece::Runway([25, 0, 39, 48]),
];

/// `flat:air:grey@0-3,0-48:grey@43-48,0-48:runway@25-39,0-16:grey@25-39,16-48` (0x74d).
const TILE074D: &[Piece] = &[
    Piece::Rect(38, [0, 0, 3, 48]),
    Piece::Rect(38, [43, 0, 48, 48]),
    Piece::Runway([25, 0, 39, 16]),
    Piece::Rect(38, [25, 16, 39, 48]),
];

/// `flat:air:grey@25-34,0-48:grey@0-41,44-48:grey@37-48,35-39:grey@37-41,39-48` (0x74e).
const TILE074E: &[Piece] = &[
    Piece::Rect(38, [25, 0, 34, 48]),
    Piece::Rect(38, [0, 44, 41, 48]),
    Piece::Rect(38, [37, 35, 48, 39]),
    Piece::Rect(38, [37, 39, 41, 48]),
];

/// `flat:air:grey@0-3,0-48:grey@43-48,0-48:grey@25-39,0-48:keys@25-39,18-22` (0x74f).
const TILE074F: &[Piece] = &[
    Piece::Rect(38, [0, 0, 3, 48]),
    Piece::Rect(38, [43, 0, 48, 48]),
    Piece::Rect(38, [25, 0, 39, 48]),
    Piece::Keys([25, 18, 39, 22]),
];

/// A runway's edge lamps, palette 219: the warm white of the always-lit lamps, as the
/// legacy painter drew them.
const EDGE_LAMP: u8 = 219;
/// The spacing of a runway's edge lamps along it, in 48ths of a side, on a grid fixed to
/// the tile so a runway crossing tiles keeps its rows.
const EDGE_LAMP_STEP_48: f32 = 8.0;
/// A dashed centre line's half width, in shares of a side (the legacy `LINE`).
const LINE_SHARE: f32 = 0.008;
/// A dashed centre line's period and first dash's start, in 48ths of a side: the legacy
/// painter's 0.12 period and 0.03 start, in shares.
const DASH_PERIOD: f32 = 5.76;
const DASH_START: f32 = 1.44;

/// A glyph's cap height and the gap between stacked lines, in font units.
const CAP: f32 = 900.0;
const LINE_GAP: f32 = 450.0;

/// The stands apron's box in metres: `x` across, `z` along.
const STAND_W: f32 = 48.0;
const STAND_L: f32 = 80.0;
/// The slab concrete and its joints: the legacy palette's 46 and 43, so the apron keeps
/// the shade its neighbouring tiedown apron sets.
const SLAB: Colour = paint_idx(46);
const JOINT: Colour = paint_idx(43);

/// How far a mark's frame plane may lie from the face under it, in metres.
const DECAL_REACH: f32 = 0.01;

/// A painted mark in 48ths of a side, with the piece that painted it: a later ground piece
/// over the same ground hides the part of the mark under it.
#[derive(Clone, Copy)]
struct Mark {
    piece: usize,
    rect: [f32; 4],
    colour: Colour,
}

/// The frame of `bounds`' top face, its normal pointing up.
fn top_frame(bounds: Box3) -> FaceFrame {
    let (min, max) = (bounds.min(), bounds.max());
    FaceFrame {
        o: [min[0], min[1], max[2]],
        u: [max[0] - min[0], 0.0, 0.0],
        v: [0.0, 0.0, -(max[2] - min[2])],
    }
}

/// Lays the convex ring `pts`, in box `[x, z]` metres, on `model` as a decal of `colour`.
fn lay_decal(
    model: &mut Model,
    budget: &mut Budget,
    bounds: Box3,
    pts: &[[f32; 2]],
    colour: Colour,
) {
    let (min, max) = (bounds.min(), bounds.max());
    let [sx, sz] = [max[0] - min[0], max[2] - min[2]];
    if sx <= 0.0 || sz <= 0.0 {
        return;
    }
    let frame = top_frame(bounds);
    let ring: Vec<[f32; 2]> = pts
        .iter()
        .map(|&[x, z]| [(x - min[0]) / sx, (max[2] - z) / sz])
        .collect();
    model.try_decal(budget, &frame, DECAL_REACH, &ring, colour.0);
}

/// Lays the rectangle `[x0, z0, x1, z1]` in metres from `bounds`' low corner as a decal.
fn lay_rect_m(
    model: &mut Model,
    budget: &mut Budget,
    bounds: Box3,
    [x0, z0, x1, z1]: [f32; 4],
    colour: Colour,
) {
    let min = bounds.min();
    lay_decal(
        model,
        budget,
        bounds,
        &[
            [min[0] + x0, min[2] + z0],
            [min[0] + x1, min[2] + z0],
            [min[0] + x1, min[2] + z1],
            [min[0] + x0, min[2] + z1],
        ],
        colour,
    );
}

/// Lays the rectangle `[x0, z0, x1, z1]` in 48ths as a decal.
fn lay_rect48(
    model: &mut Model,
    budget: &mut Budget,
    bounds: Box3,
    rect: [f32; 4],
    colour: Colour,
) {
    let [x0, z0, x1, z1] = rect;
    lay_decal(
        model,
        budget,
        bounds,
        &[
            at48(bounds, x0, z0),
            at48(bounds, x1, z0),
            at48(bounds, x1, z1),
            at48(bounds, x0, z1),
        ],
        colour,
    );
}

/// `rect` with `cut` taken out of it, as up to four rectangles (48ths).
fn subtract(rect: [f32; 4], cut: [f32; 4]) -> Vec<[f32; 4]> {
    let [x0, z0, x1, z1] = rect;
    let [cx0, cz0, cx1, cz1] = cut;
    let (ix0, iz0, ix1, iz1) = (x0.max(cx0), z0.max(cz0), x1.min(cx1), z1.min(cz1));
    if ix0 >= ix1 || iz0 >= iz1 {
        return vec![rect];
    }
    [
        [x0, z0, ix0, z1],
        [ix1, z0, x1, z1],
        [ix0, z0, ix1, iz0],
        [ix0, iz1, ix1, z1],
    ]
    .into_iter()
    .filter(|&[a, b, c, d]| a < c && b < d)
    .collect()
}

/// `marks` cut back by every ground rectangle painted after them, piece by piece.
fn cut_back(marks: Vec<Mark>, grounds: &[([f32; 4], usize)]) -> Vec<Mark> {
    let mut cut: Vec<Mark> = Vec::new();
    for mark in marks {
        let mut rects_left = vec![mark.rect];
        for &(ground, ground_piece) in grounds {
            if ground_piece > mark.piece {
                rects_left = rects_left
                    .iter()
                    .flat_map(|&rect| subtract(rect, ground))
                    .collect();
            }
        }
        cut.extend(rects_left.into_iter().map(|rect| Mark { rect, ..mark }));
    }
    cut
}

/// Paints the airfield layout `plan` on `bounds`, spending decals from `budget`.
pub(super) fn paint(bounds: Box3, plan: Plan, budget: &mut Budget) -> Model {
    match plan {
        Plan::Stands => stands(bounds, budget),
        Plan::Tiedown => tiedown(bounds, budget),
        Plan::Windsock => windsock(bounds, budget),
        Plan::Spur35Minus => spur(bounds, 35, -1.0, SPUR35_BASE, budget),
        Plan::Spur20Plus => spur(bounds, 20, 1.0, SPUR20_BASE, budget),
        Plan::YardLines => yard_lines(bounds),
        plan => layout(bounds, plan_pieces(plan), budget),
    }
}

/// The pieces of an airfield `plan` laid out as a typed table, if it has one.
fn plan_pieces(plan: Plan) -> &'static [Piece] {
    match plan {
        Plan::ParallelRunways => PARALLEL_RUNWAYS,
        Plan::Designator26 => DESIGNATOR_26,
        Plan::Tile04B7 => TILE04B7,
        Plan::Tile04B8 => TILE04B8,
        Plan::Tile04BB => TILE04BB,
        Plan::Tile04BF => TILE04BF,
        Plan::Tile04C0 => TILE04C0,
        Plan::Tile04C6 => TILE04C6,
        Plan::Tile04C7 => TILE04C7,
        Plan::Tile04C8 => TILE04C8,
        Plan::Tile04C9 => TILE04C9,
        Plan::Tile04CA => TILE04CA,
        Plan::Tile04CB => TILE04CB,
        Plan::Tile04CC => TILE04CC,
        Plan::Tile04CD => TILE04CD,
        Plan::Tile04CE => TILE04CE,
        Plan::Tile04D1 => TILE04D1,
        Plan::Tile04D3 => TILE04D3,
        Plan::Tile04DA => TILE04DA,
        Plan::Tile04DB => TILE04DB,
        Plan::Tile04DD => TILE04DD,
        Plan::Tile04DE => TILE04DE,
        Plan::Tile04DF => TILE04DF,
        Plan::Tile04E0 => TILE04E0,
        Plan::Tile04E1 => TILE04E1,
        Plan::Tile04E2 => TILE04E2,
        Plan::Tile04E3 => TILE04E3,
        Plan::Tile0738 => TILE0738,
        Plan::Tile0739 => TILE0739,
        Plan::Tile073A => TILE073A,
        Plan::Tile073B => TILE073B,
        Plan::Tile073C => TILE073C,
        Plan::Tile073D => TILE073D,
        Plan::Tile073E => TILE073E,
        Plan::Tile073F => TILE073F,
        Plan::Tile0740 => TILE0740,
        Plan::Tile0746 => TILE0746,
        Plan::Tile0747 => TILE0747,
        Plan::Tile0748 => TILE0748,
        Plan::Tile0749 => TILE0749,
        Plan::Tile074A => TILE074A,
        Plan::Tile074B => TILE074B,
        Plan::Tile074C => TILE074C,
        Plan::Tile074D => TILE074D,
        Plan::Tile074E => TILE074E,
        Plan::Tile074F => TILE074F,
        _ => &[],
    }
}

/// The canvas point `[x, z]` in 48ths of a side, laid on `bounds` as the legacy fit laid
/// its square mesh: [`plan::square`].
fn at48(bounds: Box3, x48: f32, z48: f32) -> P {
    plan::square(bounds, [x48 / 48.0, z48 / 48.0])
}

/// Lays the canvas rectangle `[x0, z0, x1, z1]` (48ths) as one quad on `paving`.
fn quad48(paving: &mut Paving, bounds: Box3, [x0, z0, x1, z1]: [f32; 4], colour: Colour) {
    paving.quad(
        [
            at48(bounds, x0, z0),
            at48(bounds, x1, z0),
            at48(bounds, x1, z1),
            at48(bounds, x0, z1),
        ],
        colour,
    );
}

/// The least and greatest of `values`, if they differ.
fn extent(values: impl Iterator<Item = f32>) -> Option<(f32, f32)> {
    let (low, high) = values.fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), v| {
        (lo.min(v), hi.max(v))
    });
    (low < high).then_some((low, high))
}

/// Paints [`Plan::Stands`]: one slab rectangle marked as tarmac, then its slab joints,
/// service road lines and stand dividers, then the lead-in lines and stop bars, each later
/// mark drawing over the ones before it, in the places the legacy apron painted them.
fn stands(bounds: Box3, budget: &mut Budget) -> Model {
    let at = |x: f32, z: f32| super::at(bounds, x / STAND_W, z / STAND_L);
    let mut paving = Paving::new(bounds);
    paving.quad(
        [
            at(0.0, 0.0),
            at(STAND_W, 0.0),
            at(STAND_W, STAND_L),
            at(0.0, STAND_L),
        ],
        SLAB,
    );
    let mut model = paving.into_model();
    model.ground(GroundKind::Tarmac, |c| c == SLAB.0 || c == JOINT.0);
    let mut mark = |rect: [f32; 4], colour: Colour| {
        let [x0, z0, x1, z1] = rect;
        lay_decal(
            &mut model,
            budget,
            bounds,
            &[at(x0, z0), at(x1, z0), at(x1, z1), at(x0, z1)],
            colour,
        );
    };
    // Slab joints: 8 m across the stand zones, and at z = 16, 40 and 64 across the apron.
    for j in [16.0, 40.0, 64.0] {
        mark([0.0, j - 0.1, STAND_W, j + 0.1], JOINT);
    }
    // The stand zones run to the stop bars' far edges, as the old partition's cells did:
    // the rows through the stop bars (midpoint z = 32 and 48) held joints and dividers.
    for zone in [(1.0, 32.5), (47.5, 79.0)] {
        for j in [8.0, 16.0, 24.0, 32.0, 40.0] {
            mark([j - 0.1, zone.0, j + 0.1, zone.1], JOINT);
        }
    }
    // The service road's lines, then the stand dividers at the edges and the middle.
    for j in [36.0, 44.0] {
        mark([0.0, j - 0.3, STAND_W, j + 0.3], MARKING);
    }
    for zone in [(1.0, 32.5), (47.5, 79.0)] {
        for divider in [(0.0, 0.3), (23.7, 24.3), (47.7, STAND_W)] {
            mark([divider.0, zone.0, divider.1, zone.1], MARKING);
        }
    }
    // The yellow lead-in lines and stop bars at each stand centre.
    for centre in [12.0, 36.0] {
        for zone in [(1.0, 32.0), (48.0, 79.0)] {
            mark([centre - 0.3, zone.0, centre + 0.3, zone.1], YELLOW);
        }
        for j in [32.0, 48.0] {
            mark([centre - 2.5, j - 0.5, centre + 2.5, j + 0.5], YELLOW);
        }
    }
    model
}

/// Whether a layout is axis-aligned rectangles only, so the partition painter lays it out
/// with nothing overlapping.
fn rect_only(pieces: &[Piece]) -> bool {
    pieces
        .iter()
        .all(|piece| matches!(piece, Piece::Rect(..) | Piece::Runway(..) | Piece::Keys(..)))
}

/// Paints a named airfield layout: the partition when it is rectangles only, else the
/// layered canvas, as the legacy compound painted its pieces in order. The ground goes in
/// first and is marked, then the painted marks are laid on it as decals.
fn layout(bounds: Box3, pieces: &[Piece], budget: &mut Budget) -> Model {
    let (mut model, marks) = if rect_only(pieces) {
        partition(bounds, pieces)
    } else {
        canvas_layout(bounds, pieces)
    };
    model.ground(GroundKind::Tarmac, |c| {
        c == paint_idx(38).0 || c == paint_idx(39).0 || c == paint_idx(43).0 || c == paint_idx(46).0
    });
    for mark in marks {
        lay_rect48(&mut model, budget, bounds, mark.rect, mark.colour);
    }
    model
}

/// Collects one runway rectangle's centre dashes (48ths) and edge-lamp points, exactly as
/// the legacy `runway` piece drew them: the grey under the dashes is the caller's one plain
/// rectangle, so only the white dashes are collected here.
fn runway_rects(
    bounds: Box3,
    [x0, z0, x1, z1]: [f32; 4],
    out: &mut Vec<([f32; 4], Colour)>,
    lamps: &mut Vec<P>,
) {
    let long_z = z1 - z0 >= x1 - x0;
    let (along0, along1) = if long_z { (z0, z1) } else { (x0, x1) };
    let length = along1 - along0;
    let half = LINE_SHARE * 48.0;
    for k in 0..16u8 {
        let start = DASH_START + f32::from(k) * DASH_PERIOD;
        if start >= length {
            break;
        }
        let end = (start + DASH_PERIOD * 0.5).min(length);
        if long_z {
            let mid = f32::midpoint(x0, x1);
            out.push(([mid - half, z0 + start, mid + half, z0 + end], MARKING));
        } else {
            let mid = f32::midpoint(z0, z1);
            out.push(([x0 + start, mid - half, x0 + end, mid + half], MARKING));
        }
    }
    for k in 0..8u8 {
        let s48 = (f32::from(k) + 0.5) * EDGE_LAMP_STEP_48;
        if s48 < along0 || s48 > along1 {
            continue;
        }
        for across in if long_z { [x0, x1] } else { [z0, z1] } {
            lamps.push(if long_z {
                at48(bounds, across, s48)
            } else {
                at48(bounds, s48, across)
            });
        }
    }
}

/// Expands threshold `keys` (48ths) into its white bars, collecting its threshold-lamp
/// points, exactly as the legacy `keys` piece drew them.
#[expect(
    clippy::indexing_slicing,
    reason = "along is 0 or 1, the two corners of the rectangle"
)]
fn keys_rects(
    bounds: Box3,
    [x0, z0, x1, z1]: [f32; 4],
    out: &mut Vec<([f32; 4], Colour)>,
    lamps: &mut Vec<(P, u8)>,
) {
    // Counts and shares are worked in fractions of a side, as the legacy painter worked
    // them: a lamp count at a half ratio rounds by the fractions' own arithmetic.
    let low = [x0, z0];
    let high = [x1, z1];
    let size = [x1 - x0, z1 - z0];
    let along = usize::from(size[0] < size[1]);
    let long = high[along] / 48.0 - low[along] / 48.0;
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a side is at most one tile, so at most 16 bars"
    )]
    let count = ((long * 16.0).round() as u8).max(2);
    let share = long / f32::from(count);
    for k in 0..count {
        let from = (f32::from(k).mul_add(share, 0.25 * share) + low[along] / 48.0) * 48.0;
        let to = from + 0.5 * share * 48.0;
        let rect = if along == 0 {
            [from, z0, to, z1]
        } else {
            [x0, from, x1, to]
        };
        out.push((rect, MARKING));
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a side is at most one tile, so at most 24 lamps"
    )]
    let lamp_count = ((long / (2.0 / 48.0)).round() as u8).max(2);
    let step = long / f32::from(lamp_count);
    for k in 0..lamp_count {
        let s = ((f32::from(k) + 0.5).mul_add(step, low[along] / 48.0)) * 48.0;
        for side in 0..2 {
            let at = if along == 0 {
                at48(bounds, s, [z0, z1][side])
            } else {
                at48(bounds, [x0, x1][side], s)
            };
            lamps.push((at, THRESHOLD_LAMP));
        }
    }
}

/// A threshold row's yellow lamps, palette 218, as the legacy `keys` piece drew them.
const THRESHOLD_LAMP: u8 = 218;

/// Paints a rectangle-only layout as a partition of its ground pieces alone (each runway
/// one plain grey rectangle), and collects its marks: the breaks of every ground piece
/// along both axes, each cell in the colour of the last ground piece covering it, runs
/// joined along `x` then down `z`, so nothing overlaps and nothing is cut around a mark.
/// A mark under a later ground piece is cut back to the part still showing.
fn partition(bounds: Box3, pieces: &[Piece]) -> (Model, Vec<Mark>) {
    let mut rects: Vec<([f32; 4], Colour, usize)> = Vec::new();
    let mut marks: Vec<Mark> = Vec::new();
    let mut lamps: Vec<P> = Vec::new();
    let mut key_lamps: Vec<(P, u8)> = Vec::new();
    for (piece_at, piece) in pieces.iter().enumerate() {
        match *piece {
            Piece::Rect(index, r) => {
                rects.push((r.map(f32::from), paint_idx(index), piece_at));
            }
            Piece::Runway(r) => {
                let rect = r.map(f32::from);
                rects.push((rect, ASPHALT, piece_at));
                let mut dashes: Vec<([f32; 4], Colour)> = Vec::new();
                runway_rects(bounds, rect, &mut dashes, &mut lamps);
                marks.extend(dashes.into_iter().map(|(rect, colour)| Mark {
                    piece: piece_at,
                    rect,
                    colour,
                }));
            }
            Piece::Keys(r) => {
                let mut bars: Vec<([f32; 4], Colour)> = Vec::new();
                keys_rects(bounds, r.map(f32::from), &mut bars, &mut key_lamps);
                marks.extend(bars.into_iter().map(|(rect, colour)| Mark {
                    piece: piece_at,
                    rect,
                    colour,
                }));
            }
            _ => {}
        }
    }
    // A later ground piece painted over a mark hides it there, as it did on the canvas.
    let grounds: Vec<([f32; 4], usize)> = rects
        .iter()
        .map(|&(rect, _, piece)| (rect, piece))
        .collect();
    let marks = cut_back(marks, &grounds);
    let mut xs: Vec<f32> = Vec::new();
    let mut zs: Vec<f32> = Vec::new();
    for ([x0, z0, x1, z1], _, _) in &rects {
        xs.push(*x0);
        xs.push(*x1);
        zs.push(*z0);
        zs.push(*z1);
    }
    xs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(core::cmp::Ordering::Equal));
    xs.dedup_by(|a, b| a.to_bits() == b.to_bits());
    zs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(core::cmp::Ordering::Equal));
    zs.dedup_by(|a, b| a.to_bits() == b.to_bits());
    let colour_at = |cx: f32, cz: f32| {
        rects
            .iter()
            .rev()
            .find(|([x0, z0, x1, z1], _, _)| cx >= *x0 && cx <= *x1 && cz >= *z0 && cz <= *z1)
            .map(|(_, colour, _)| *colour)
    };
    let mut paving = Paving::new(bounds);
    // The runs still growing down `z`: `x0`, `x1`, where each began and its colour.
    let mut open: Vec<(f32, f32, f32, Colour)> = Vec::new();
    for rows in zs.windows(2) {
        let &[z0, z1] = rows else { continue };
        let zc = f32::midpoint(z0, z1);
        let mut runs: Vec<(f32, f32, f32, Colour)> = Vec::new();
        for cols in xs.windows(2) {
            let &[x0, x1] = cols else { continue };
            let Some(colour) = colour_at(f32::midpoint(x0, x1), zc) else {
                continue;
            };
            match runs.last_mut() {
                Some(run) if run.3 == colour && run.1.to_bits() == x0.to_bits() => run.1 = x1,
                _ => runs.push((x0, x1, z0, colour)),
            }
        }
        for &(x0, x1, from, c) in &open {
            match runs.iter_mut().find(|r| {
                r.0.to_bits() == x0.to_bits() && r.1.to_bits() == x1.to_bits() && r.3 == c
            }) {
                Some(run) => run.2 = from,
                None => quad48(&mut paving, bounds, [x0, from, x1, z0], c),
            }
        }
        open = runs;
    }
    if let Some(z_end) = zs.last() {
        for (x0, x1, from, c) in open {
            quad48(&mut paving, bounds, [x0, from, x1, *z_end], c);
        }
    }
    let mut model = paving.into_model();
    for at in lamps {
        model.lamp([at[0], LAMP_HEIGHT_M, at[1]], EDGE_LAMP);
    }
    for (at, index) in key_lamps {
        model.lamp([at[0], LAMP_HEIGHT_M, at[1]], index);
    }
    (model, marks)
}

/// Paints a layout with bands, polygons, octagons, diamonds, `none@` cuts or designator
/// text on a layered [`Canvas`], pieces in order, later over earlier: marks and glyphs on
/// bare ground stay on the canvas, while a runway paints one grey rectangle and its dashes
/// and threshold bars are collected to lay as decals on the finished ground.
fn canvas_layout(bounds: Box3, pieces: &[Piece]) -> (Model, Vec<Mark>) {
    let mut canvas = Canvas::blank(bounds);
    canvas.min_width(plan::HAIRLINE_M);
    let mut model = Model::new();
    let mut marks: Vec<Mark> = Vec::new();
    let mut grounds: Vec<([f32; 4], usize)> = Vec::new();
    for (piece_at, piece) in pieces.iter().enumerate() {
        match *piece {
            Piece::Rect(index, r) => {
                let rect = r.map(f32::from);
                grounds.push((rect, piece_at));
                canvas.paint_rect(
                    at48(bounds, rect[0], rect[1]),
                    at48(bounds, rect[2], rect[3]),
                    paint_idx(index),
                );
            }
            Piece::Runway(r) => {
                let rect = r.map(f32::from);
                grounds.push((rect, piece_at));
                canvas.paint_rect(
                    at48(bounds, rect[0], rect[1]),
                    at48(bounds, rect[2], rect[3]),
                    ASPHALT,
                );
                let mut dashes: Vec<([f32; 4], Colour)> = Vec::new();
                let mut lamps: Vec<P> = Vec::new();
                runway_rects(bounds, rect, &mut dashes, &mut lamps);
                marks.extend(dashes.into_iter().map(|(rect, colour)| Mark {
                    piece: piece_at,
                    rect,
                    colour,
                }));
                for at in lamps {
                    canvas.lamp(at, EDGE_LAMP);
                }
            }
            Piece::Keys(r) => {
                let mut bars: Vec<([f32; 4], Colour)> = Vec::new();
                let mut key_lamps: Vec<(P, u8)> = Vec::new();
                keys_rects(bounds, r.map(f32::from), &mut bars, &mut key_lamps);
                marks.extend(bars.into_iter().map(|(rect, colour)| Mark {
                    piece: piece_at,
                    rect,
                    colour,
                }));
                for (at, index) in key_lamps {
                    canvas.lamp(at, index);
                }
            }
            Piece::Polygon(index, points) => {
                let outline: Vec<P> = points.iter().map(|[x, z]| [x / 48.0, z / 48.0]).collect();
                plan::polygon(&mut canvas, bounds, &outline, Some(paint_idx(index)));
            }
            Piece::Cut(points) => {
                let outline: Vec<P> = points.iter().map(|[x, z]| [x / 48.0, z / 48.0]).collect();
                plan::polygon(&mut canvas, bounds, &outline, None);
            }
            Piece::Text(index, text, turn, r) => {
                model.push(text_model(
                    bounds,
                    text,
                    turn,
                    r.map(f32::from),
                    paint_idx(index),
                ));
            }
        }
    }
    model.push(canvas.into_model());
    (model, cut_back(marks, &grounds))
}

/// Paints `text` stretched to the canvas rectangle `[x0, z0, x1, z1]` (48ths), `turn`
/// quarter-turns toward `+x`, each convex glyph piece on a canvas of its own.
fn text_model(bounds: Box3, text: &str, turn: u8, rect48: [f32; 4], colour: Colour) -> Model {
    let [rx0, rz0, rx1, rz1] = rect48.map(|v| v / 48.0);
    let mut pieces: Vec<Vec<[f32; 2]>> = Vec::new();
    let mut baseline = 0.0;
    for line in text.split('.') {
        let first = pieces.len();
        let mut pen = 0.0;
        for c in line.chars() {
            let Some(&(_, advance, glyph)) = GLYPHS.iter().find(|g| g.0 == c) else {
                continue;
            };
            pieces.extend(
                glyph
                    .iter()
                    .map(|piece| piece.iter().map(|[x, y]| [pen + x, baseline + y]).collect()),
            );
            pen += advance;
        }
        if let Some(set) = pieces.get_mut(first..)
            && let Some((left, right)) = extent(set.iter().flatten().map(|p| p[0]))
        {
            let shift = -f32::midpoint(left, right);
            for point in set.iter_mut().flatten() {
                point[0] += shift;
            }
        }
        baseline -= CAP + LINE_GAP;
    }
    let Some((u0, u1)) = extent(pieces.iter().flatten().map(|p| p[0])) else {
        return Model::new();
    };
    let Some((v0, v1)) = extent(pieces.iter().flatten().map(|p| p[1])) else {
        return Model::new();
    };
    let [w, h] = [rx1 - rx0, rz1 - rz0];
    let place = |[x, y]: [f32; 2]| {
        let (u, v) = ((x - u0) / (u1 - u0), (y - v0) / (v1 - v0));
        let canvas: P = match turn {
            0 => [u.mul_add(w, rx0), (-v).mul_add(h, rz1)],
            1 => [v.mul_add(w, rx0), u.mul_add(h, rz0)],
            2 => [(-u).mul_add(w, rx1), v.mul_add(h, rz0)],
            _ => [(-v).mul_add(w, rx1), (-u).mul_add(h, rz1)],
        };
        plan::square(bounds, canvas)
    };
    let mut model = Model::new();
    for piece in pieces {
        let outline: Vec<P> = piece.into_iter().map(place).collect();
        let mut canvas = Canvas::blank(bounds);
        canvas.paint_convex(&outline, colour);
        model.push(canvas.into_model());
    }
    model
}

/// The tiedown apron's count of places a row, and its line width in metres.
const TIEDOWN_COUNT: u8 = 5;
const TIEDOWN_LINE: f32 = 0.6;

/// Paints [`Plan::Tiedown`] in box metres: one asphalt rectangle marked as tarmac, then
/// white edge lines, a yellow taxilane and two rows of yellow tie-down tees facing it.
fn tiedown(bounds: Box3, budget: &mut Budget) -> Model {
    let [w, _, l] = bounds.size();
    let min = bounds.min();
    let mut paving = Paving::new(bounds);
    paving.quad(
        [
            [min[0], min[2]],
            [min[0] + w, min[2]],
            [min[0] + w, min[2] + l],
            [min[0], min[2] + l],
        ],
        ASPHALT,
    );
    let mut model = paving.into_model();
    model.ground(GroundKind::Tarmac, |c| c == ASPHALT.0);
    for z in [1.5, l - 1.5] {
        lay_rect_m(
            &mut model,
            budget,
            bounds,
            [0.0, z - TIEDOWN_LINE / 2.0, w, z + TIEDOWN_LINE / 2.0],
            MARKING,
        );
    }
    lay_rect_m(
        &mut model,
        budget,
        bounds,
        [
            0.0,
            l * 0.5 - TIEDOWN_LINE / 2.0,
            w,
            l * 0.5 + TIEDOWN_LINE / 2.0,
        ],
        YELLOW,
    );
    let pitch = w / f32::from(TIEDOWN_COUNT);
    for (row, toward) in [(l * 0.22, 1.0f32), (l * 0.78, -1.0f32)] {
        for i in 0..TIEDOWN_COUNT {
            let x = pitch * (f32::from(i) + 0.5);
            let tip = row + toward * 5.0;
            lay_rect_m(
                &mut model,
                budget,
                bounds,
                [
                    x - TIEDOWN_LINE / 2.0,
                    row.min(tip),
                    x + TIEDOWN_LINE / 2.0,
                    row.max(tip),
                ],
                YELLOW,
            );
            lay_rect_m(
                &mut model,
                budget,
                bounds,
                [
                    x - 2.0,
                    row - TIEDOWN_LINE / 2.0,
                    x + 2.0,
                    row + TIEDOWN_LINE / 2.0,
                ],
                YELLOW,
            );
        }
    }
    model
}

/// Paints [`Plan::Windsock`]: the grass rectangle, then a white segmented circle and an
/// orange base square laid on it as decals. The grass is a fan from the centre whose edges
/// run out at the ring segments' boundary angles (and triangles filling the corners past
/// the fan's chords), so each segment and each eighth of the base square lies inside one
/// ground triangle instead of across a diagonal.
fn windsock(bounds: Box3, budget: &mut Budget) -> Model {
    let [w, _, l] = bounds.size();
    let min = bounds.min();
    let centre = [min[0] + w / 2.0, min[2] + l / 2.0];
    let radius = w.min(l) * 0.35;
    let (inner, outer) = (radius - 0.35, radius + 0.35);
    // The point where the ray at `angle` from the centre meets a box of half extents
    // `[hx, hz]` around it.
    let ray_exit = |angle: f32, [hx, hz]: [f32; 2]| {
        let d = [angle.cos(), angle.sin()];
        let mut t = f32::INFINITY;
        for (component, half) in [(d[0], hx), (d[1], hz)] {
            if component.abs() > 1e-6 {
                t = t.min(half / component.abs());
            }
        }
        [centre[0] + d[0] * t, centre[1] + d[1] * t]
    };
    let grass = paint_idx(194);
    let mut paving = Paving::new(bounds);
    let exits: Vec<P> = (0..8u8)
        .map(|k| {
            ray_exit(
                core::f32::consts::TAU * f32::from(k) / 8.0,
                [w / 2.0, l / 2.0],
            )
        })
        .collect();
    for (&a, &b) in exits
        .iter()
        .zip(exits.iter().cycle().skip(1))
        .take(exits.len())
    {
        paving.quad([centre, a, b, b], grass);
    }
    for sx in [-1.0, 1.0] {
        for sz in [-1.0, 1.0] {
            let corner = [centre[0] + sx * w / 2.0, centre[1] + sz * l / 2.0];
            let angle = (sz * l / 2.0)
                .atan2(sx * w / 2.0)
                .rem_euclid(core::f32::consts::TAU);
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "an angle in 0..TAU over eight sectors gives a sector in 0..8"
            )]
            let k = (angle / (core::f32::consts::TAU / 8.0)) as usize % 8;
            let (Some(&a), Some(&b)) = (exits.get(k), exits.get((k + 1) % 8)) else {
                continue;
            };
            let is_exit = |p: P| (p[0] - corner[0]).abs() < 1e-4 && (p[1] - corner[1]).abs() < 1e-4;
            if !is_exit(a) && !is_exit(b) {
                paving.quad([a, corner, b, b], grass);
            }
        }
    }
    let mut model = paving.into_model();
    for k in 0..8u8 {
        let step = core::f32::consts::TAU / 8.0;
        let a0 = step * f32::from(k);
        let point = |r: f32, t: f32| {
            let a = a0 + step * (2.0 / 3.0) * t;
            [centre[0] + r * a.cos(), centre[1] + r * a.sin()]
        };
        lay_decal(
            &mut model,
            budget,
            bounds,
            &[
                point(outer, 0.0),
                point(outer, 1.0),
                point(inner, 1.0),
                point(inner, 0.0),
            ],
            MARKING,
        );
    }
    // The base square in the fan's eight sectors, each sector's decal inside one ground
    // triangle: the triangle from the centre to where the sector's rays meet the square.
    for k in 0..8u8 {
        let next = (k + 1) % 8;
        lay_decal(
            &mut model,
            budget,
            bounds,
            &[
                centre,
                ray_exit(core::f32::consts::TAU * f32::from(k) / 8.0, [0.6, 0.6]),
                ray_exit(core::f32::consts::TAU * f32::from(next) / 8.0, [0.6, 0.6]),
            ],
            paint_idx(80),
        );
    }
    model
}

/// The paved pentagon of [`Plan::Spur35Minus`], `grey@160-320` on the unit square (48ths).
const SPUR35_BASE: &[[f32; 2]] = &[
    [0.0, 32.0],
    [0.0, 0.0],
    [48.0, 0.0],
    [48.0, 48.0],
    [16.0, 48.0],
];
/// The paved pentagon of [`Plan::Spur20Plus`], `grey@118-272` on the unit square (48ths).
const SPUR20_BASE: &[[f32; 2]] = &[
    [26.0, 48.0],
    [0.0, 48.0],
    [0.0, 0.0],
    [48.0, 0.0],
    [48.0, 32.0],
];

/// `subject` clipped to the convex polygon `clip`, by Sutherland-Hodgman against each of
/// its edges, the inside being the side its middle lies on.
fn clip_convex(subject: &[P], clip: &[P]) -> Vec<P> {
    let centre = clip
        .iter()
        .fold([0.0f32, 0.0f32], |[x, z], p| [x + p[0], z + p[1]]);
    let n = clip.len().max(1) as f32;
    let centre = [centre[0] / n, centre[1] / n];
    let mut out: Vec<P> = subject.to_vec();
    for (a, b) in clip.iter().zip(clip.iter().cycle().skip(1)) {
        if out.is_empty() {
            break;
        }
        let edge = [b[0] - a[0], b[1] - a[1]];
        let inside = |p: &P| edge[0] * (p[1] - a[1]) - edge[1] * (p[0] - a[0]);
        let want = inside(&centre);
        let mut clipped: Vec<P> = Vec::new();
        for (p, q) in out.iter().zip(out.iter().cycle().skip(1)) {
            let (dp, dq) = (inside(p), inside(q));
            let (pin, qin) = (dp * want >= 0.0, dq * want >= 0.0);
            if qin {
                if !pin {
                    let t = dp / (dp - dq);
                    clipped.push([p[0] + t * (q[0] - p[0]), p[1] + t * (q[1] - p[1])]);
                }
                clipped.push(*q);
            } else if pin {
                let t = dp / (dp - dq);
                clipped.push([p[0] + t * (q[0] - p[0]), p[1] + t * (q[1] - p[1])]);
            }
        }
        out = clipped;
    }
    out
}

/// Paints a taxiway [`Plan::Spur35Minus`] or [`Plan::Spur20Plus`] in box metres on its
/// paved `base` pentagon: a yellow centre line and a runway holding position, the lines
/// only over what is paved.
fn spur(bounds: Box3, hold48: u8, toward: f32, base: &[[f32; 2]], budget: &mut Budget) -> Model {
    let [w, _, l] = bounds.size();
    let min = bounds.min();
    let at_m = |x: f32, z: f32| [min[0] + x, min[2] + z];
    let mut canvas = Canvas::blank(bounds);
    canvas.min_width(plan::HAIRLINE_M);
    let outline: Vec<P> = base.iter().map(|[x, z]| [x / 48.0, z / 48.0]).collect();
    plan::polygon(&mut canvas, bounds, &outline, Some(ASPHALT));
    let mut model = canvas.into_model();
    model.ground(GroundKind::Tarmac, |c| c == ASPHALT.0);
    // Each line rect clipped to the paved pentagon, laid over the grey: the clip keeps
    // the lines off the bare ground with no face under them for a decal to miss.
    let base_box: Vec<P> = outline.iter().map(|&q| plan::square(bounds, q)).collect();
    let mut over = |model: &mut Model, x0: f32, z0: f32, x1: f32, z1: f32| {
        let rect = [at_m(x0, z0), at_m(x1, z0), at_m(x1, z1), at_m(x0, z1)];
        let clipped = clip_convex(&rect, &base_box);
        if clipped.len() >= 3 {
            lay_decal(model, budget, bounds, &clipped, YELLOW);
        }
    };
    over(&mut model, w / 2.0 - 0.4, 0.0, w / 2.0 + 0.4, l);
    let at = f32::from(hold48) / 48.0 * l;
    for offset in [0.6, 1.8] {
        let solid = at - toward * offset;
        over(
            &mut model,
            0.0,
            solid - TIEDOWN_LINE / 2.0,
            w,
            solid + TIEDOWN_LINE / 2.0,
        );
        let dashed = at + toward * offset;
        for k in 0..16u8 {
            let x = 2.5 * f32::from(k);
            if x >= w {
                break;
            }
            over(
                &mut model,
                x,
                dashed - TIEDOWN_LINE / 2.0,
                (x + 1.5).min(w),
                dashed + TIEDOWN_LINE / 2.0,
            );
        }
    }
    model
}

/// Paints [`Plan::YardLines`]: track lines and the yard's two flat blocks, turned a half turn
/// as the legacy scenery frame turned them.
fn yard_lines(bounds: Box3) -> Model {
    let at_s = |x: f32, z: f32| super::at(bounds, x, z);
    // The tracks in the roof-dark paint, the blocks in the two wall paints.
    let dark = paint_idx(10);
    let mut lines: Vec<[P; 4]> = Vec::new();
    // The outer tracks run along the box's edges, as a flat tile fills its box.
    for zz in [0.998, 0.955, 0.912, 0.132, 0.089, 0.045, 0.002] {
        lines.push([
            at_s(0.15, zz - 0.002),
            at_s(1.0, zz - 0.002),
            at_s(1.0, zz + 0.002),
            at_s(0.15, zz + 0.002),
        ]);
    }
    lines.push([
        at_s(0.0, 0.497),
        at_s(0.18, 0.497),
        at_s(0.18, 0.503),
        at_s(0.0, 0.503),
    ]);
    let mut paving = Paving::new(bounds);
    for line in &lines {
        paving.quad(*line, dark);
    }
    for (u0, v0, u1, v1, colour) in [
        (0.38, 0.2, 0.62, 0.8, paint_idx(53)),
        (0.18, 0.4, 0.38, 0.6, paint_idx(61)),
    ] {
        paving.quad(
            [at_s(u0, v0), at_s(u1, v0), at_s(u1, v1), at_s(u0, v1)],
            colour,
        );
    }
    paving.into_model()
}

#[cfg(test)]
mod tests {
    use super::super::{FlatTile, Params};
    use super::*;
    use stunt_core::world::OpenModelMesh;

    const ALL: [Plan; 46] = [
        Plan::ParallelRunways,
        Plan::Designator26,
        Plan::Tile04B7,
        Plan::Tile04B8,
        Plan::Tile04BB,
        Plan::Tile04BF,
        Plan::Tile04C0,
        Plan::Tile04C6,
        Plan::Tile04C7,
        Plan::Tile04C8,
        Plan::Tile04C9,
        Plan::Tile04CA,
        Plan::Tile04CB,
        Plan::Tile04CC,
        Plan::Tile04CD,
        Plan::Tile04CE,
        Plan::Tile04D1,
        Plan::Tile04D3,
        Plan::Tile04DA,
        Plan::Tile04DB,
        Plan::Tile04DD,
        Plan::Tile04DE,
        Plan::Tile04DF,
        Plan::Tile04E0,
        Plan::Tile04E1,
        Plan::Tile04E2,
        Plan::Tile04E3,
        Plan::Tile0738,
        Plan::Tile0739,
        Plan::Tile073A,
        Plan::Tile073B,
        Plan::Tile073C,
        Plan::Tile073D,
        Plan::Tile073E,
        Plan::Tile073F,
        Plan::Tile0740,
        Plan::Tile0746,
        Plan::Tile0747,
        Plan::Tile0748,
        Plan::Tile0749,
        Plan::Tile074A,
        Plan::Tile074B,
        Plan::Tile074C,
        Plan::Tile074D,
        Plan::Tile074E,
        Plan::Tile074F,
    ];

    /// The real box of the row drawing `plan`, and its kind.
    fn row(plan: Plan) -> (Kind, [f32; 3]) {
        match plan {
            Plan::ParallelRunways => (Kind::Airfield, [64.0, 0.0, 84.0]),
            Plan::Designator26 => (Kind::Airfield, [4.0, 0.0, 6.0]),
            Plan::Stands => (Kind::Apron, [48.0, 0.0, 80.0]),
            _ => (Kind::Airfield, [64.0, 0.0, 64.0]),
        }
    }

    fn params(plan: Plan) -> Params {
        Params {
            kind: row(plan).0,
            road: Vec::new(),
            features: Vec::new(),
            bands: Vec::new(),
            base: None,
            jag: None,
            dash_count: None,
            link: Vec::new(),
            style: None,
            curve: None,
            layout: None,
            drawing: None,
            footprint: None,
            inside: None,
            plan: Some(plan),
            outline: None,
            ground: None,
            trim: None,
            scene: None,
            shape: None,
            furrows: false,
        }
    }

    /// The mesh of `plan` in its row's box at `budget`.
    fn mesh(plan: Plan, budget: u32) -> OpenModelMesh {
        let (_, size) = row(plan);
        let site = Site {
            size,
            seed: 0,
            budget,
        };
        let mut model = Model::new();
        FlatTile::build(&params(plan), &site, &mut model);
        model.finish_with(size, FlatTile::FIT)
    }

    #[test]
    fn each_plan_draws_the_same_at_its_floor_budget_as_at_a_huge_one() {
        for plan in [Plan::ParallelRunways, Plan::Designator26, Plan::Stands] {
            let at_floor = mesh(plan, 200);
            let at_huge = mesh(plan, 100_000);
            assert_eq!(
                at_floor.triangles.len(),
                at_huge.triangles.len(),
                "{plan:?} draws a different triangle count at budget 200 than at 100000"
            );
            assert!(
                at_floor.triangles.len() <= 200,
                "{plan:?} draws {} triangles, over the 200 floor",
                at_floor.triangles.len()
            );
            assert!(!at_floor.triangles.is_empty(), "{plan:?} draws nothing");
        }
    }

    /// The solid colour covering `p` in `mesh`, if any triangle does: the last covering
    /// triangle wins, as a later decal draws over the ground under it.
    fn colour_at(mesh: &OpenModelMesh, p: [f32; 2]) -> Option<[u8; 3]> {
        let cross = |a: [f32; 2], b: [f32; 2], c: [f32; 2]| {
            (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
        };
        let mut found = None;
        for (index, (tri, _)) in mesh.triangles.iter().enumerate() {
            let q = tri.map(|v| [v[0], v[2]]);
            let area = cross(q[0], q[1], q[2]);
            if area.abs() <= 1e-12 {
                continue;
            }
            let sign = if area > 0.0 { 1.0 } else { -1.0 };
            if sign * cross(q[0], q[1], p) >= -1e-4
                && sign * cross(q[1], q[2], p) >= -1e-4
                && sign * cross(q[2], q[0], p) >= -1e-4
            {
                let colours = &mesh.corner_colours[index];
                found = Some(colours[0]);
            }
        }
        found
    }

    /// The covered area of `mesh`'s ground, its trailing decals not counted again.
    fn covered(mesh: &OpenModelMesh) -> f32 {
        mesh.triangles[..mesh.triangles.len() - mesh.decals]
            .iter()
            .map(|([a, b, c], _)| {
                let (u, v) = ([b[0] - a[0], b[2] - a[2]], [c[0] - a[0], c[2] - a[2]]);
                0.5 * (u[0] * v[1] - u[1] * v[0]).abs()
            })
            .sum()
    }

    #[test]
    fn the_stands_keep_their_markings_and_slabs() {
        let (_, size) = row(Plan::Stands);
        let bounds = Box3::from_size(size).expect("a box");
        let ours = mesh(Plan::Stands, 200);
        // Box metres from the low corner, as the legacy apron was authored.
        let at_m = |x: f32, z: f32| super::super::at(bounds, x / STAND_W, z / STAND_L);
        for (x, z, want, what) in [
            (4.0, 10.0, SLAB.0, "slab"),
            (4.0, 34.0, SLAB.0, "middle slab"),
            (4.0, 31.7, SLAB.0, "slab beside a stop bar"),
            (24.0, 16.0, MARKING.0, "a divider across a joint"),
            (16.0, 10.0, JOINT.0, "a vertical joint"),
            (8.0, 70.0, JOINT.0, "an 8 m joint"),
            (4.0, 16.0, JOINT.0, "a horizontal joint"),
            (4.0, 40.0, JOINT.0, "the middle joint"),
            (12.0, 10.0, YELLOW.0, "a lead-in line"),
            (36.0, 60.0, YELLOW.0, "the far lead-in line"),
            (12.0, 32.0, YELLOW.0, "a stop bar"),
            (24.0, 10.0, MARKING.0, "a stand divider"),
            (0.15, 10.0, MARKING.0, "the edge divider"),
            (4.0, 36.0, MARKING.0, "a service road line"),
            (4.0, 44.0, MARKING.0, "the other service road line"),
        ] {
            assert_eq!(
                colour_at(&ours, at_m(x, z)),
                Some(want),
                "{what} at ({x}, {z})"
            );
        }
        // The apron covers its whole tile, as the legacy fill did.
        let area = size[0] * size[2];
        assert!(
            (covered(&ours) - area).abs() <= 1e-3 * area,
            "the stands cover {} of {area}",
            covered(&ours)
        );
    }

    /// One ported row: id, kind, plan, real box (flat) and budget.
    struct PortedRow {
        id: u16,
        kind: Kind,
        plan: Plan,
        size: [f32; 3],
        budget: u32,
    }

    const PORTED: &[PortedRow] = &[
        PortedRow {
            id: 0x04B7,
            kind: Kind::Airfield,
            plan: Plan::Tile04B7,
            size: [512.0, 0.0, 374.0],
            budget: 420,
        },
        PortedRow {
            id: 0x04B8,
            kind: Kind::Airfield,
            plan: Plan::Tile04B8,
            size: [512.0, 0.0, 374.0],
            budget: 220,
        },
        PortedRow {
            id: 0x04B9,
            kind: Kind::Airfield,
            plan: Plan::YardLines,
            size: [1024.0, 0.0, 368.0],
            budget: 200,
        },
        PortedRow {
            id: 0x04BB,
            kind: Kind::Airfield,
            plan: Plan::Tile04BB,
            size: [128.0, 0.0, 84.0],
            budget: 200,
        },
        PortedRow {
            id: 0x04BC,
            kind: Kind::Airfield,
            plan: Plan::Tile04BB,
            size: [256.0, 0.0, 84.0],
            budget: 200,
        },
        PortedRow {
            id: 0x04BE,
            kind: Kind::WindsockCircle,
            plan: Plan::Windsock,
            size: [12.0, 0.0, 16.0],
            budget: 200,
        },
        PortedRow {
            id: 0x04BF,
            kind: Kind::Airfield,
            plan: Plan::Tile04BF,
            size: [128.0, 0.0, 84.0],
            budget: 200,
        },
        PortedRow {
            id: 0x04C0,
            kind: Kind::Airfield,
            plan: Plan::Tile04C0,
            size: [128.0, 0.0, 128.0],
            budget: 560,
        },
        PortedRow {
            id: 0x04C2,
            kind: Kind::Apron,
            plan: Plan::Tiedown,
            size: [64.0, 0.0, 44.0],
            budget: 200,
        },
        PortedRow {
            id: 0x04C6,
            kind: Kind::Airfield,
            plan: Plan::Tile04C6,
            size: [128.0, 0.0, 84.0],
            budget: 200,
        },
        PortedRow {
            id: 0x04C7,
            kind: Kind::Airfield,
            plan: Plan::Tile04C7,
            size: [128.0, 0.0, 68.0],
            budget: 200,
        },
        PortedRow {
            id: 0x04C8,
            kind: Kind::Airfield,
            plan: Plan::Tile04C8,
            size: [128.0, 0.0, 384.0],
            budget: 200,
        },
        PortedRow {
            id: 0x04C9,
            kind: Kind::Airfield,
            plan: Plan::Tile04C9,
            size: [128.0, 0.0, 68.0],
            budget: 200,
        },
        PortedRow {
            id: 0x04CA,
            kind: Kind::Airfield,
            plan: Plan::Tile04CA,
            size: [128.0, 0.0, 384.0],
            budget: 1080,
        },
        PortedRow {
            id: 0x04CB,
            kind: Kind::Airfield,
            plan: Plan::Tile04CB,
            size: [128.0, 0.0, 384.0],
            budget: 300,
        },
        PortedRow {
            id: 0x04CC,
            kind: Kind::Airfield,
            plan: Plan::Tile04CC,
            size: [128.0, 0.0, 128.0],
            budget: 600,
        },
        PortedRow {
            id: 0x04CD,
            kind: Kind::Airfield,
            plan: Plan::Tile04CD,
            size: [128.0, 0.0, 384.0],
            budget: 1260,
        },
        PortedRow {
            id: 0x04CE,
            kind: Kind::Airfield,
            plan: Plan::Tile04CE,
            size: [128.0, 0.0, 68.0],
            budget: 200,
        },
        PortedRow {
            id: 0x04D1,
            kind: Kind::Airfield,
            plan: Plan::Tile04D1,
            size: [128.0, 0.0, 96.0],
            budget: 260,
        },
        PortedRow {
            id: 0x04D3,
            kind: Kind::Airfield,
            plan: Plan::Tile04D3,
            size: [128.0, 0.0, 128.0],
            budget: 260,
        },
        PortedRow {
            id: 0x04DA,
            kind: Kind::Airfield,
            plan: Plan::Tile04DA,
            size: [64.0, 0.0, 84.0],
            budget: 350,
        },
        PortedRow {
            id: 0x04DB,
            kind: Kind::Airfield,
            plan: Plan::Tile04DB,
            size: [64.0, 0.0, 68.0],
            budget: 200,
        },
        PortedRow {
            id: 0x04DD,
            kind: Kind::Airfield,
            plan: Plan::Tile04DD,
            size: [64.0, 0.0, 84.0],
            budget: 200,
        },
        PortedRow {
            id: 0x04DE,
            kind: Kind::Airfield,
            plan: Plan::Tile04DE,
            size: [64.0, 0.0, 84.0],
            budget: 200,
        },
        PortedRow {
            id: 0x04DF,
            kind: Kind::Airfield,
            plan: Plan::Tile04DF,
            size: [64.0, 0.0, 84.0],
            budget: 400,
        },
        PortedRow {
            id: 0x04E0,
            kind: Kind::Airfield,
            plan: Plan::Tile04E0,
            size: [64.0, 0.0, 68.0],
            budget: 200,
        },
        PortedRow {
            id: 0x04E1,
            kind: Kind::Airfield,
            plan: Plan::Tile04E1,
            size: [64.0, 0.0, 68.0],
            budget: 200,
        },
        PortedRow {
            id: 0x04E2,
            kind: Kind::Airfield,
            plan: Plan::Tile04E2,
            size: [64.0, 0.0, 84.0],
            budget: 200,
        },
        PortedRow {
            id: 0x04E3,
            kind: Kind::Airfield,
            plan: Plan::Tile04E3,
            size: [64.0, 0.0, 84.0],
            budget: 200,
        },
        PortedRow {
            id: 0x04F4,
            kind: Kind::Spur,
            plan: Plan::Spur35Minus,
            size: [24.0, 0.0, 128.0],
            budget: 200,
        },
        PortedRow {
            id: 0x04F5,
            kind: Kind::Spur,
            plan: Plan::Spur20Plus,
            size: [24.0, 0.0, 128.0],
            budget: 200,
        },
        PortedRow {
            id: 0x0738,
            kind: Kind::Airfield,
            plan: Plan::Tile0738,
            size: [800.0, 0.0, 124.0],
            budget: 200,
        },
        PortedRow {
            id: 0x0739,
            kind: Kind::Airfield,
            plan: Plan::Tile0739,
            size: [400.0, 0.0, 124.0],
            budget: 1080,
        },
        PortedRow {
            id: 0x073A,
            kind: Kind::Airfield,
            plan: Plan::Tile073A,
            size: [144.0, 0.0, 106.0],
            budget: 240,
        },
        PortedRow {
            id: 0x073B,
            kind: Kind::Airfield,
            plan: Plan::Tile073B,
            size: [128.0, 0.0, 124.0],
            budget: 890,
        },
        PortedRow {
            id: 0x073C,
            kind: Kind::Airfield,
            plan: Plan::Tile073C,
            size: [128.0, 0.0, 106.0],
            budget: 380,
        },
        PortedRow {
            id: 0x073D,
            kind: Kind::Airfield,
            plan: Plan::Tile073D,
            size: [408.0, 0.0, 124.0],
            budget: 1180,
        },
        PortedRow {
            id: 0x073E,
            kind: Kind::Airfield,
            plan: Plan::Tile073E,
            size: [128.0, 0.0, 106.0],
            budget: 480,
        },
        PortedRow {
            id: 0x073F,
            kind: Kind::Airfield,
            plan: Plan::Tile073F,
            size: [128.0, 0.0, 106.0],
            budget: 670,
        },
        PortedRow {
            id: 0x0740,
            kind: Kind::Airfield,
            plan: Plan::Tile0740,
            size: [152.0, 0.0, 108.0],
            budget: 420,
        },
        PortedRow {
            id: 0x0741,
            kind: Kind::Airfield,
            plan: Plan::Tile0738,
            size: [800.0, 0.0, 124.0],
            budget: 200,
        },
        PortedRow {
            id: 0x0746,
            kind: Kind::Airfield,
            plan: Plan::Tile0746,
            size: [10.0, 0.0, 2.0],
            budget: 200,
        },
        PortedRow {
            id: 0x0747,
            kind: Kind::Airfield,
            plan: Plan::Tile0747,
            size: [10.0, 0.0, 2.0],
            budget: 300,
        },
        PortedRow {
            id: 0x0748,
            kind: Kind::Airfield,
            plan: Plan::Tile0748,
            size: [80.0, 0.0, 104.0],
            budget: 200,
        },
        PortedRow {
            id: 0x0749,
            kind: Kind::Airfield,
            plan: Plan::Tile0749,
            size: [64.0, 0.0, 72.0],
            budget: 240,
        },
        PortedRow {
            id: 0x074A,
            kind: Kind::Airfield,
            plan: Plan::Tile074A,
            size: [64.0, 0.0, 72.0],
            budget: 300,
        },
        PortedRow {
            id: 0x074B,
            kind: Kind::Airfield,
            plan: Plan::Tile074B,
            size: [64.0, 0.0, 72.0],
            budget: 200,
        },
        PortedRow {
            id: 0x074C,
            kind: Kind::Airfield,
            plan: Plan::Tile074C,
            size: [64.0, 0.0, 72.0],
            budget: 200,
        },
        PortedRow {
            id: 0x074D,
            kind: Kind::Airfield,
            plan: Plan::Tile074D,
            size: [64.0, 0.0, 72.0],
            budget: 200,
        },
        PortedRow {
            id: 0x074E,
            kind: Kind::Airfield,
            plan: Plan::Tile074E,
            size: [88.0, 0.0, 104.0],
            budget: 200,
        },
        PortedRow {
            id: 0x074F,
            kind: Kind::Airfield,
            plan: Plan::Tile074F,
            size: [64.0, 0.0, 72.0],
            budget: 200,
        },
    ];

    /// The mesh of `kind`/`plan` in `size` at `budget`.
    fn mesh_for(kind: Kind, plan: Plan, size: [f32; 3], budget: u32) -> OpenModelMesh {
        let site = Site {
            size,
            seed: 0,
            budget,
        };
        let mut model = Model::new();
        FlatTile::build(&params_kind(kind, plan), &site, &mut model);
        model.finish_with(size, FlatTile::FIT)
    }

    fn params_kind(kind: Kind, plan: Plan) -> Params {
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
            drawing: None,
            footprint: None,
            plan: Some(plan),
            outline: None,
            ground: None,
            trim: None,
            scene: None,
            shape: None,
            furrows: false,
        }
    }

    #[test]
    fn every_ported_row_draws_the_same_at_its_budget_as_at_a_huge_one() {
        for row in PORTED {
            let at_budget = mesh_for(row.kind, row.plan, row.size, row.budget);
            let at_huge = mesh_for(row.kind, row.plan, row.size, 100_000);
            assert_eq!(
                at_budget.triangles.len(),
                at_huge.triangles.len(),
                "{:#06X} draws a different triangle count at budget {} than at 100000",
                row.id,
                row.budget
            );
            assert!(
                at_budget.triangles.len() <= row.budget as usize,
                "{:#06X} draws {} triangles, over its budget {}",
                row.id,
                at_budget.triangles.len(),
                row.budget
            );
            assert!(
                !at_budget.triangles.is_empty(),
                "{:#06X} draws nothing",
                row.id
            );
        }
    }

    #[test]
    fn every_ported_row_passes_the_recipe_harness() {
        use crate::testing::{CheckOpts, RecipeCase, check_recipe};
        let cases: Vec<RecipeCase<'_, Params>> = vec![
            RecipeCase {
                label: "0x04dc",
                params: params_kind(Kind::Airfield, Plan::ParallelRunways),
                toml: r#"{ kind = "airfield", plan = "parallel_runways" }"#,
                flat: true,
            },
            RecipeCase {
                label: "0x04c3",
                params: params_kind(Kind::Apron, Plan::Stands),
                toml: r#"{ kind = "apron", plan = "stands" }"#,
                flat: true,
            },
            RecipeCase {
                label: "0x0742",
                params: params_kind(Kind::Airfield, Plan::Designator26),
                toml: r#"{ kind = "airfield", plan = "designator_26" }"#,
                flat: true,
            },
            RecipeCase {
                label: "0x04b7",
                params: params_kind(Kind::Airfield, Plan::Tile04B7),
                toml: r#"{ kind = "airfield", plan = "tile_04b7" }"#,
                flat: true,
            },
            RecipeCase {
                label: "0x04b8",
                params: params_kind(Kind::Airfield, Plan::Tile04B8),
                toml: r#"{ kind = "airfield", plan = "tile_04b8" }"#,
                flat: true,
            },
            RecipeCase {
                label: "0x04b9",
                params: params_kind(Kind::Airfield, Plan::YardLines),
                toml: r#"{ kind = "airfield", plan = "yard_lines" }"#,
                flat: false,
            },
            RecipeCase {
                label: "0x04bb",
                params: params_kind(Kind::Airfield, Plan::Tile04BB),
                toml: r#"{ kind = "airfield", plan = "tile_04bb" }"#,
                flat: true,
            },
            RecipeCase {
                label: "0x04bc",
                params: params_kind(Kind::Airfield, Plan::Tile04BB),
                toml: r#"{ kind = "airfield", plan = "tile_04bb" }"#,
                flat: true,
            },
            RecipeCase {
                label: "0x04be",
                params: params_kind(Kind::WindsockCircle, Plan::Windsock),
                toml: r#"{ kind = "windsock_circle", plan = "windsock" }"#,
                flat: true,
            },
            RecipeCase {
                label: "0x04bf",
                params: params_kind(Kind::Airfield, Plan::Tile04BF),
                toml: r#"{ kind = "airfield", plan = "tile_04bf" }"#,
                flat: true,
            },
            RecipeCase {
                label: "0x04c0",
                params: params_kind(Kind::Airfield, Plan::Tile04C0),
                toml: r#"{ kind = "airfield", plan = "tile_04c0" }"#,
                flat: true,
            },
            RecipeCase {
                label: "0x04c2",
                params: params_kind(Kind::Apron, Plan::Tiedown),
                toml: r#"{ kind = "apron", plan = "tiedown" }"#,
                flat: true,
            },
            RecipeCase {
                label: "0x04c6",
                params: params_kind(Kind::Airfield, Plan::Tile04C6),
                toml: r#"{ kind = "airfield", plan = "tile_04c6" }"#,
                flat: true,
            },
            RecipeCase {
                label: "0x04c7",
                params: params_kind(Kind::Airfield, Plan::Tile04C7),
                toml: r#"{ kind = "airfield", plan = "tile_04c7" }"#,
                flat: true,
            },
            RecipeCase {
                label: "0x04c8",
                params: params_kind(Kind::Airfield, Plan::Tile04C8),
                toml: r#"{ kind = "airfield", plan = "tile_04c8" }"#,
                flat: true,
            },
            RecipeCase {
                label: "0x04c9",
                params: params_kind(Kind::Airfield, Plan::Tile04C9),
                toml: r#"{ kind = "airfield", plan = "tile_04c9" }"#,
                flat: true,
            },
            RecipeCase {
                label: "0x04ca",
                params: params_kind(Kind::Airfield, Plan::Tile04CA),
                toml: r#"{ kind = "airfield", plan = "tile_04ca" }"#,
                flat: true,
            },
            RecipeCase {
                label: "0x04cb",
                params: params_kind(Kind::Airfield, Plan::Tile04CB),
                toml: r#"{ kind = "airfield", plan = "tile_04cb" }"#,
                flat: true,
            },
            RecipeCase {
                label: "0x04cc",
                params: params_kind(Kind::Airfield, Plan::Tile04CC),
                toml: r#"{ kind = "airfield", plan = "tile_04cc" }"#,
                flat: true,
            },
            RecipeCase {
                label: "0x04cd",
                params: params_kind(Kind::Airfield, Plan::Tile04CD),
                toml: r#"{ kind = "airfield", plan = "tile_04cd" }"#,
                flat: true,
            },
            RecipeCase {
                label: "0x04ce",
                params: params_kind(Kind::Airfield, Plan::Tile04CE),
                toml: r#"{ kind = "airfield", plan = "tile_04ce" }"#,
                flat: true,
            },
            RecipeCase {
                label: "0x04d1",
                params: params_kind(Kind::Airfield, Plan::Tile04D1),
                toml: r#"{ kind = "airfield", plan = "tile_04d1" }"#,
                flat: true,
            },
            RecipeCase {
                label: "0x04d3",
                params: params_kind(Kind::Airfield, Plan::Tile04D3),
                toml: r#"{ kind = "airfield", plan = "tile_04d3" }"#,
                flat: true,
            },
            RecipeCase {
                label: "0x04da",
                params: params_kind(Kind::Airfield, Plan::Tile04DA),
                toml: r#"{ kind = "airfield", plan = "tile_04da" }"#,
                flat: true,
            },
            RecipeCase {
                label: "0x04db",
                params: params_kind(Kind::Airfield, Plan::Tile04DB),
                toml: r#"{ kind = "airfield", plan = "tile_04db" }"#,
                flat: true,
            },
            RecipeCase {
                label: "0x04dd",
                params: params_kind(Kind::Airfield, Plan::Tile04DD),
                toml: r#"{ kind = "airfield", plan = "tile_04dd" }"#,
                flat: true,
            },
            RecipeCase {
                label: "0x04de",
                params: params_kind(Kind::Airfield, Plan::Tile04DE),
                toml: r#"{ kind = "airfield", plan = "tile_04de" }"#,
                flat: true,
            },
            RecipeCase {
                label: "0x04df",
                params: params_kind(Kind::Airfield, Plan::Tile04DF),
                toml: r#"{ kind = "airfield", plan = "tile_04df" }"#,
                flat: true,
            },
            RecipeCase {
                label: "0x04e0",
                params: params_kind(Kind::Airfield, Plan::Tile04E0),
                toml: r#"{ kind = "airfield", plan = "tile_04e0" }"#,
                flat: true,
            },
            RecipeCase {
                label: "0x04e1",
                params: params_kind(Kind::Airfield, Plan::Tile04E1),
                toml: r#"{ kind = "airfield", plan = "tile_04e1" }"#,
                flat: true,
            },
            RecipeCase {
                label: "0x04e2",
                params: params_kind(Kind::Airfield, Plan::Tile04E2),
                toml: r#"{ kind = "airfield", plan = "tile_04e2" }"#,
                flat: true,
            },
            RecipeCase {
                label: "0x04e3",
                params: params_kind(Kind::Airfield, Plan::Tile04E3),
                toml: r#"{ kind = "airfield", plan = "tile_04e3" }"#,
                flat: true,
            },
            RecipeCase {
                label: "0x04f4",
                params: params_kind(Kind::Spur, Plan::Spur35Minus),
                toml: r#"{ kind = "spur", plan = "spur_35_minus" }"#,
                flat: true,
            },
            RecipeCase {
                label: "0x04f5",
                params: params_kind(Kind::Spur, Plan::Spur20Plus),
                toml: r#"{ kind = "spur", plan = "spur_20_plus" }"#,
                flat: true,
            },
            RecipeCase {
                label: "0x0738",
                params: params_kind(Kind::Airfield, Plan::Tile0738),
                toml: r#"{ kind = "airfield", plan = "tile_0738" }"#,
                flat: true,
            },
            RecipeCase {
                label: "0x0739",
                params: params_kind(Kind::Airfield, Plan::Tile0739),
                toml: r#"{ kind = "airfield", plan = "tile_0739" }"#,
                flat: true,
            },
            RecipeCase {
                label: "0x073a",
                params: params_kind(Kind::Airfield, Plan::Tile073A),
                toml: r#"{ kind = "airfield", plan = "tile_073a" }"#,
                flat: true,
            },
            RecipeCase {
                label: "0x073b",
                params: params_kind(Kind::Airfield, Plan::Tile073B),
                toml: r#"{ kind = "airfield", plan = "tile_073b" }"#,
                flat: true,
            },
            RecipeCase {
                label: "0x073c",
                params: params_kind(Kind::Airfield, Plan::Tile073C),
                toml: r#"{ kind = "airfield", plan = "tile_073c" }"#,
                flat: true,
            },
            RecipeCase {
                label: "0x073d",
                params: params_kind(Kind::Airfield, Plan::Tile073D),
                toml: r#"{ kind = "airfield", plan = "tile_073d" }"#,
                flat: true,
            },
            RecipeCase {
                label: "0x073e",
                params: params_kind(Kind::Airfield, Plan::Tile073E),
                toml: r#"{ kind = "airfield", plan = "tile_073e" }"#,
                flat: true,
            },
            RecipeCase {
                label: "0x073f",
                params: params_kind(Kind::Airfield, Plan::Tile073F),
                toml: r#"{ kind = "airfield", plan = "tile_073f" }"#,
                flat: true,
            },
            RecipeCase {
                label: "0x0740",
                params: params_kind(Kind::Airfield, Plan::Tile0740),
                toml: r#"{ kind = "airfield", plan = "tile_0740" }"#,
                flat: true,
            },
            RecipeCase {
                label: "0x0741",
                params: params_kind(Kind::Airfield, Plan::Tile0738),
                toml: r#"{ kind = "airfield", plan = "tile_0738" }"#,
                flat: true,
            },
            RecipeCase {
                label: "0x0746",
                params: params_kind(Kind::Airfield, Plan::Tile0746),
                toml: r#"{ kind = "airfield", plan = "tile_0746" }"#,
                flat: true,
            },
            RecipeCase {
                label: "0x0747",
                params: params_kind(Kind::Airfield, Plan::Tile0747),
                toml: r#"{ kind = "airfield", plan = "tile_0747" }"#,
                flat: true,
            },
            RecipeCase {
                label: "0x0748",
                params: params_kind(Kind::Airfield, Plan::Tile0748),
                toml: r#"{ kind = "airfield", plan = "tile_0748" }"#,
                flat: true,
            },
            RecipeCase {
                label: "0x0749",
                params: params_kind(Kind::Airfield, Plan::Tile0749),
                toml: r#"{ kind = "airfield", plan = "tile_0749" }"#,
                flat: true,
            },
            RecipeCase {
                label: "0x074a",
                params: params_kind(Kind::Airfield, Plan::Tile074A),
                toml: r#"{ kind = "airfield", plan = "tile_074a" }"#,
                flat: true,
            },
            RecipeCase {
                label: "0x074b",
                params: params_kind(Kind::Airfield, Plan::Tile074B),
                toml: r#"{ kind = "airfield", plan = "tile_074b" }"#,
                flat: true,
            },
            RecipeCase {
                label: "0x074c",
                params: params_kind(Kind::Airfield, Plan::Tile074C),
                toml: r#"{ kind = "airfield", plan = "tile_074c" }"#,
                flat: true,
            },
            RecipeCase {
                label: "0x074d",
                params: params_kind(Kind::Airfield, Plan::Tile074D),
                toml: r#"{ kind = "airfield", plan = "tile_074d" }"#,
                flat: true,
            },
            RecipeCase {
                label: "0x074e",
                params: params_kind(Kind::Airfield, Plan::Tile074E),
                toml: r#"{ kind = "airfield", plan = "tile_074e" }"#,
                flat: true,
            },
            RecipeCase {
                label: "0x074f",
                params: params_kind(Kind::Airfield, Plan::Tile074F),
                toml: r#"{ kind = "airfield", plan = "tile_074f" }"#,
                flat: true,
            },
        ];
        check_recipe::<FlatTile>(
            &cases,
            &[(2500, 1)],
            CheckOpts {
                fit: FlatTile::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    /// Each plan's white edge lamps and yellow threshold lamps.
    #[rustfmt::skip]
    const LAMPS: [(Plan, usize, usize); 33] = [
        (Plan::ParallelRunways, 24, 0), (Plan::Tile04BB, 24, 0), (Plan::Tile04BF, 24, 0),
        (Plan::Tile04C0, 24, 0), (Plan::Tile04C6, 24, 0), (Plan::Tile04C7, 12, 0),
        (Plan::Tile04C9, 12, 0), (Plan::Tile04CC, 12, 0), (Plan::Tile04CE, 12, 0),
        (Plan::Tile04DA, 8, 22), (Plan::Tile04DB, 0, 12), (Plan::Tile04DD, 24, 0),
        (Plan::Tile04DE, 24, 0), (Plan::Tile04DF, 0, 22), (Plan::Tile04E0, 4, 12),
        (Plan::Tile04E1, 12, 0), (Plan::Tile04E2, 12, 0), (Plan::Tile04E3, 12, 0),
        (Plan::Tile0738, 12, 0), (Plan::Tile0739, 12, 0), (Plan::Tile073A, 12, 0),
        (Plan::Tile073B, 12, 0), (Plan::Tile073C, 12, 0), (Plan::Tile073D, 12, 0),
        (Plan::Tile073E, 12, 0), (Plan::Tile073F, 12, 0), (Plan::Tile0740, 12, 0),
        (Plan::Tile0749, 8, 20), (Plan::Tile074A, 24, 0), (Plan::Tile074B, 8, 0),
        (Plan::Tile074C, 12, 4), (Plan::Tile074D, 4, 0), (Plan::Tile074F, 0, 14),
    ];

    #[test]
    fn each_plan_carries_its_lamps() {
        for plan in ALL {
            let want = LAMPS
                .iter()
                .find(|l| l.0 == plan)
                .map_or((0, 0), |l| (l.1, l.2));
            let lamps = mesh(plan, 100_000).lamps;
            let of = |paint: u8| lamps.iter().filter(|l| l.1 == paint).count();
            assert_eq!((of(EDGE_LAMP), of(THRESHOLD_LAMP)), want, "{plan:?}");
            assert_eq!(lamps.len(), want.0 + want.1, "{plan:?}");
        }
    }

    #[test]
    fn edge_lamps_stand_on_the_tile_grid() {
        for plan in ALL {
            let (_, size) = row(plan);
            let bounds = Box3::from_size(size).unwrap();
            let (min, [w, _, l]) = (bounds.min(), bounds.size());
            for ([x, y, z], paint) in mesh(plan, 100_000).lamps {
                assert!((y - 0.3).abs() < 1e-4, "{plan:?}: a lamp at height {y}");
                if paint != EDGE_LAMP {
                    continue;
                }
                // Stations lie 4, 12, ... 44 of 48 along the runway, whichever way it runs.
                let on_grid = |share: f32| {
                    let station = (share * 48.0 - 4.0) / EDGE_LAMP_STEP_48;
                    (station - station.round()).abs() < 1e-3
                };
                assert!(
                    on_grid((x - min[0]) / w) || on_grid((z - min[2]) / l),
                    "{plan:?}: a lamp off the grid at [{x}, {z}]"
                );
            }
        }
    }

    /// The paved spans, in 48ths, along one side of `plan`'s canvas: `z` 0 or 48, `x` 0 or 48.
    fn side(plan: Plan, side: Edge) -> String {
        let mesh = mesh(plan, 100_000);
        let bounds = Box3::from_size(row(plan).1).unwrap();
        let mut spans = Vec::new();
        let mut from = None;
        for k in 0..=48u8 {
            let t = f32::from(k) + 0.5;
            let [x, z] = match side {
                Edge::Z0 => [t, 0.2],
                Edge::Z48 => [t, 47.8],
                Edge::X0 => [0.2, t],
                Edge::X48 => [47.8, t],
            };
            let paved = k < 48 && colour_at(&mesh, at48(bounds, x, z)).is_some();
            match (paved, from) {
                (true, None) => from = Some(k),
                (false, Some(start)) => {
                    spans.push(format!("{start}-{k}"));
                    from = None;
                }
                _ => {}
            }
        }
        spans.join("+")
    }

    #[derive(Clone, Copy, Debug)]
    enum Edge {
        Z0,
        Z48,
        X0,
        X48,
    }

    #[test]
    fn the_runway_sides_of_neighbouring_plans_agree() {
        use Edge::{X0, X48, Z0, Z48};
        use Plan::*;
        let groups: [(&str, &[(Plan, Edge)]); 4] = [
            (
                "0-6+8-19+29-40+42-48",
                &[
                    (ParallelRunways, Z0),
                    (ParallelRunways, Z48),
                    (Tile04BB, X0),
                    (Tile04BF, X0),
                    (Tile04BF, X48),
                    (Tile04C6, X48),
                    (Tile04DA, Z0),
                    (Tile04DD, Z48),
                    (Tile04DE, Z0),
                    (Tile04DF, Z48),
                ],
            ),
            (
                "0-7+18-30+41-48",
                &[
                    (Tile04C7, X0),
                    (Tile04C9, X0),
                    (Tile04C9, X48),
                    (Tile04CE, X48),
                    (Tile04DB, Z48),
                    (Tile04E0, Z0),
                    (Tile04E1, Z0),
                    (Tile04E1, Z48),
                ],
            ),
            (
                "0-3+8-15+25-39+43-48",
                &[
                    (Tile0749, Z0),
                    (Tile074A, Z0),
                    (Tile074A, Z48),
                    (Tile074B, Z0),
                    (Tile074B, Z48),
                ],
            ),
            (
                "0-3+25-39+43-48",
                &[
                    (Tile0749, Z48),
                    (Tile074C, Z0),
                    (Tile074D, Z0),
                    (Tile074D, Z48),
                    (Tile074F, Z0),
                    (Tile074F, Z48),
                ],
            ),
        ];
        for (want, sides) in groups {
            for &(plan, at) in sides {
                assert_eq!(side(plan, at), want, "{plan:?} at {at:?}");
            }
        }
        let pairs = [
            ((Tile04E2, Z0), (Tile04E3, Z48)),
            ((Tile04C0, X0), (Tile04C0, X48)),
            ((Tile04CC, X0), (Tile04CC, X48)),
            ((Tile073B, X0), (Tile0739, X0)),
            ((Tile073B, X0), (Tile073D, X48)),
            ((Tile073E, X0), (Tile073F, X0)),
        ];
        for ((a, at_a), (b, at_b)) in pairs {
            assert_eq!(side(a, at_a), side(b, at_b), "{a:?} and {b:?}");
        }
    }

    #[test]
    fn a_row_cannot_name_another_kinds_plan() {
        let mut params = params(Plan::Stands);
        params.kind = Kind::Spur;
        assert!(FlatTile::check(&params).is_err());
    }
}
