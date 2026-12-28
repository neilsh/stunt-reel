//! Desert canyon tiles (#2332): broad flat-topped rock mesas that fill a wide, low tile, with
//! open V gorges between them.
//!
//! Each kind is a table of pieces drawn across a prop sheet's top view: `p` runs left to right
//! and `q` bottom to top, so `x = 1 - p` and `z = q`.
//! Heights are shares of the box height, and every value is chosen by eye.

mod features;
mod hills;
mod roads;
mod tiles;

use serde::Deserialize;

use features::Stone;
use tiles::Mass;

use super::grounds::MOUTH_ROCK;
use crate::parts::rock::Profile;
use crate::prelude::*;
use crate::solid::{dot, facet, facing};

/// The canyon recipe.
#[derive(Clone, Copy, Debug)]
pub struct Canyon;

/// Which canyon tile a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// Two mesas on the left and one long mesa on the right, split by crossing gorges.
    Quartered,
    /// Two long mesas with a zigzag gorge between them.
    TwinRidge,
    /// Two buttes, one with a falling tail, joined over a gap by a natural rock arch.
    NaturalBridge,
    /// A ramp of rock rising to a broad finger, with a thinner finger beside it.
    Fork,
    /// A high neck of rock and a lower head that slopes away.
    Headland,
    /// One broad mesa over most of its tile.
    Tableland,
    /// A mesa curving round a bay with a dry pan.
    Horseshoe,
    /// A ridge, a big wedge and a low block, all apart.
    Broken,
    /// A ramp of rock from a point to a cliff.
    Wedge,
    /// A C of low mesa round a dry pan, with a block apart.
    PlayaRing,
    /// A bar that hooks over, and apart from it a ramp rising to a cliff.
    Hook,
    /// Two long shards side by side and a broad block across their end.
    Shards,
    /// A hill spur: two tops on its near edge, falling past a level bench to the ground.
    Spur,
    /// A ridge of two dark-capped mesas and a saddle, beside a dry floor.
    CleftRidge,
    /// Two dark-capped buttes round a lake inlet, with a low terrace and its pinnacles.
    PoolPoint,
    /// A capped crag against the tile's sides, with a fallen stone.
    CappedCrag,
    /// A cliff aproned out to the far side, with fallen stones.
    ApronCliff,
    /// Four corner masses round a gorge pool, dammed across its south side.
    GorgeDam,
    /// Four corner masses round a gorge pool, closed by a rock lip.
    GorgePool,
    /// North and south cliffs and a saddle round a pool at its west edge.
    EdgePool,
    /// Two masses round an inlet opening on the near edge.
    Inlet,
    /// A point cliff jutting from the far side, with a fallen stone.
    PointCliff,
    /// A shoulder cliff along the near edge, with fallen stones.
    ShoulderCliff,
    /// A slanting cliff mass, with a fallen stone.
    SlantCliff,
    /// Four masses round a pool basin.
    PoolBasin,
    /// The pool basin, a channel let through its south rim.
    PoolOutlet,
    /// The pool basin, a low sill across its outlet.
    PoolSill,
    /// A sand mesa ramped up to a cap, with a road at its foot.
    MesaRamp,
    /// The mesa ramp turned end for end.
    MesaRampTurned,
    /// A stepped sand mesa beside a shelf, with a road along it.
    MesaStep,
    /// A peaked shelf with a ramp up to it, and a road along its foot.
    Shelf,
    /// A mountain bored through along `q`, with a road through the bore.
    BoredWest,
    /// The bored mountain turned end for end.
    BoredEast,
    /// A hill bored through along `p`.
    BoredHill,
    /// One pointed crest over most of its tile.
    Crest,
    /// Two peaks with a road through the pass between them.
    Pass,
    /// One pointed peak in a corner mass.
    Corner,
    /// One pointed peak over a many-sided outline.
    Peaks,
}

/// What a canyon row says.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which tile it is.
    pub kind: Kind,
}

impl Recipe for Canyon {
    const NAME: &'static str = "canyon";
    /// Room for the largest kind, which draws 324.
    const FLOOR: u32 = 330;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let Ok(bounds) = site.box3() else {
            return;
        };
        let mut rng = site.rng("rock");
        let mut budget = site.budget();
        let mut whole = true;
        let ramp = wall_ramp(p.kind);
        for piece in pieces(p.kind) {
            whole &= piece.lay(bounds, &mut rng, &mut budget, m, whole, ramp);
        }
        m.ground(GroundKind::Tarmac, |colour| colour == swatch::ROAD.0);
    }
}

/// One cut across a mesa: its `q`, then from left to right the `p` of its left foot, left rim,
/// right rim and right foot, and the height of its rim.
#[derive(Clone, Copy, Debug)]
struct Cut(f32, [f32; 4], f32);

/// One section through an arch, square to its curve: the `p` and height of its top edge, the `p`
/// and height of its underside, then the `q` of its front and back edges on top and below.
#[derive(Clone, Copy, Debug)]
struct Rib([f32; 2], [f32; 2], [f32; 2], [f32; 2]);

/// One piece of a tile, in shares of its box.
#[derive(Clone, Copy, Debug)]
enum Piece {
    /// A flat-topped rock mass through its cuts, from the lowest `q` to the highest.
    Mesa(&'static [Cut]),
    /// A worn rock arch through its ribs, from the lowest `p` to the highest. The first and last
    /// rib stand inside the rock either side, so the arch has no ends.
    Arch(&'static [Rib]),
    /// A rock mass of any outline.
    Mass(Mass),
    /// A [`Piece::Mass`] that keeps its corners on a box side where written, under a lip.
    Pinned(Mass),
    /// A dry pan inside these corners, each `[p, q]`.
    Pan(&'static [[f32; 2]]),
    /// The hill spur surface.
    Spur,
    /// Level water inside these corners, each `[p, q]`, at the water's height.
    Water(&'static [[f32; 2]]),
    /// A vertical rock wall along the segment, facing the third value's plan direction.
    Lip([[f32; 2]; 2], [[f32; 2]; 2], [f32; 2]),
    /// Fallen stones, one per entry.
    Stones(&'static [Stone]),
    /// A hexahedron from points `[p, q, h]`: bottom four, then top four.
    Block([[f32; 3]; 8]),
    /// A level road quad over these `p` and `q` ranges at this height.
    Road([f32; 2], [f32; 2], f32),
    /// A low concrete hexahedron, its corners as [`Piece::Block`]'s.
    Sill([[f32; 3]; 8]),
    /// A pointed peak over this outline to this apex at this height.
    Peak(&'static [[f32; 2]], [f32; 2], Profile),
    /// The gorge dam: two concrete blocks and two small piers.
    Dam,
}

/// The pieces of `kind`.
const fn pieces(kind: Kind) -> &'static [Piece] {
    match kind {
        // The long gorge runs straight through, so the end view is a wide V.
        Kind::Quartered => &[
            // The long right-hand mesa.
            Piece::Mesa(&[
                Cut(0.00, [0.55, 0.64, 0.86, 0.93], 1.00),
                Cut(0.18, [0.56, 0.67, 0.91, 1.00], 1.00),
                Cut(0.36, [0.55, 0.64, 0.88, 0.97], 1.00),
                Cut(0.52, [0.54, 0.62, 0.82, 0.92], 1.00),
                Cut(0.69, [0.55, 0.65, 0.91, 1.00], 1.00),
                Cut(0.85, [0.56, 0.66, 0.92, 1.0 + JITTER], 1.00),
                Cut(1.00, [0.62, 0.70, 0.84, 0.91], 1.00),
            ]),
            // The back left mesa.
            Piece::Mesa(&[
                Cut(0.55, [0.05, 0.13, 0.28, 0.37], 1.00),
                Cut(0.69, [0.01, 0.09, 0.33, 0.43], 1.00),
                Cut(0.85, [0.00, 0.07, 0.38, 0.47], 1.00),
                Cut(1.00, [0.00, 0.07, 0.42, 0.49], 1.00),
            ]),
            // The front left mesa.
            Piece::Mesa(&[
                Cut(0.00, [0.00, 0.05, 0.37, 0.45], 1.00),
                Cut(0.17, [0.00, 0.05, 0.41, 0.49], 1.00),
                Cut(0.33, [0.00, 0.08, 0.37, 0.47], 1.00),
                Cut(0.48, [0.08, 0.17, 0.32, 0.41], 1.00),
            ]),
        ],
        Kind::TwinRidge => &[
            // The left mesa.
            Piece::Mesa(&[
                Cut(0.00, [0.10, 0.17, 0.29, 0.37], 1.00),
                Cut(0.19, [0.12, 0.19, 0.32, 0.39], 1.00),
                Cut(0.37, [0.00, 0.09, 0.31, 0.39], 1.00),
                Cut(0.52, [0.00, 0.08, 0.28, 0.36], 1.00),
                Cut(0.72, [0.08, 0.15, 0.30, 0.37], 1.00),
                Cut(0.86, [0.03, 0.11, 0.27, 0.35], 1.00),
                Cut(1.00, [0.00, 0.08, 0.25, 0.33], 1.00),
            ]),
            // The right mesa.
            Piece::Mesa(&[
                Cut(0.00, [0.45, 0.52, 0.62, 0.73], 1.00),
                Cut(0.18, [0.47, 0.54, 0.65, 0.76], 1.00),
                Cut(0.33, [0.46, 0.54, 0.65, 0.76], 1.00),
                Cut(0.53, [0.43, 0.51, 0.63, 0.74], 1.00),
                Cut(0.70, [0.44, 0.52, 0.62, 0.73], 1.00),
                Cut(0.86, [0.43, 0.51, 0.64, 0.75], 1.00),
                Cut(1.00, [0.43, 0.50, 0.63, 0.74], 1.00),
            ]),
            // Its shoulder, joined low down, so a notch stands between the two tops.
            Piece::Mesa(&[
                Cut(0.04, [0.68, 0.76, 0.80, 0.87], 0.80),
                Cut(0.18, [0.69, 0.78, 0.89, 0.96], 0.92),
                Cut(0.34, [0.69, 0.79, 0.93, 1.00], 1.00),
                Cut(0.52, [0.68, 0.76, 0.86, 0.93], 0.94),
                Cut(0.70, [0.68, 0.74, 0.80, 0.88], 0.78),
                Cut(0.88, [0.69, 0.77, 0.84, 0.92], 0.88),
                Cut(1.00, [0.68, 0.76, 0.82, 0.90], 0.88),
            ]),
        ],
        // Nothing stands under the span between the two buttes.
        Kind::NaturalBridge => &[
            // The big butte and its tail, which falls away to the front.
            Piece::Mesa(&[
                Cut(0.00, [0.13, 0.18, 0.27, 0.33], 0.14),
                Cut(0.18, [0.09, 0.17, 0.30, 0.39], 0.48),
                Cut(0.36, [0.12, 0.20, 0.305, 0.405], 0.82),
                Cut(0.48, [0.00, 0.13, 0.43, 0.47], 1.00),
                Cut(0.64, [0.00, 0.11, 0.495, 0.495], 1.00),
                Cut(0.81, [0.07, 0.18, 0.45, 0.50], 1.00),
                Cut(1.00, [0.25, 0.31, 0.37, 0.43], 1.00),
            ]),
            // The smaller butte.
            Piece::Mesa(&[
                Cut(0.40, [0.77, 0.83, 0.90, 0.95], 1.00),
                Cut(0.53, [0.70, 0.75, 0.93, 1.00], 1.00),
                Cut(0.68, [0.69, 0.69, 0.92, 1.00], 1.00),
                Cut(0.82, [0.70, 0.76, 0.90, 0.99], 1.00),
                Cut(0.94, [0.78, 0.83, 0.88, 0.93], 1.00),
            ]),
            // The arch: thinnest off the middle, and swelling into both buttes.
            Piece::Arch(&[
                Rib([0.480, 1.00], [0.500, 0.00], [0.588, 0.735], [0.600, 0.715]),
                Rib([0.524, 1.00], [0.534, 0.34], [0.604, 0.708], [0.612, 0.692]),
                Rib(
                    [0.546, 0.955],
                    [0.546, 0.62],
                    [0.626, 0.688],
                    [0.622, 0.684],
                ),
                Rib(
                    [0.572, 0.975],
                    [0.560, 0.88],
                    [0.618, 0.676],
                    [0.634, 0.672],
                ),
                Rib([0.604, 0.99], [0.600, 0.93], [0.636, 0.680], [0.640, 0.668]),
                Rib(
                    [0.634, 0.940],
                    [0.630, 0.90],
                    [0.630, 0.676],
                    [0.636, 0.674],
                ),
                Rib(
                    [0.656, 0.965],
                    [0.652, 0.79],
                    [0.616, 0.690],
                    [0.630, 0.680],
                ),
                Rib(
                    [0.672, 0.955],
                    [0.668, 0.54],
                    [0.622, 0.704],
                    [0.620, 0.692],
                ),
                Rib([0.690, 1.00], [0.676, 0.26], [0.602, 0.716], [0.612, 0.704]),
                Rib([0.745, 1.00], [0.715, 0.00], [0.594, 0.730], [0.606, 0.716]),
            ]),
        ],
        Kind::Fork => &[
            Piece::Mass(tiles::FORK_BASE),
            Piece::Mass(tiles::FORK_FINGER),
        ],
        Kind::Headland => &[
            Piece::Mass(tiles::HEADLAND_NECK),
            Piece::Mass(tiles::HEADLAND_HEAD),
        ],
        Kind::Tableland => &[Piece::Mass(tiles::TABLELAND)],
        Kind::Horseshoe => &[
            Piece::Mass(tiles::HORSESHOE),
            Piece::Pan(&tiles::HORSESHOE_PAN),
        ],
        Kind::Broken => &[
            Piece::Mass(tiles::BROKEN_WEDGE),
            Piece::Mass(tiles::BROKEN_WALL),
            Piece::Mass(tiles::BROKEN_BLOCK),
        ],
        Kind::Wedge => &[Piece::Mass(tiles::WEDGE)],
        Kind::PlayaRing => &[
            Piece::Mass(tiles::RING),
            Piece::Pan(&tiles::RING_PAN),
            Piece::Mass(tiles::RING_OUTLIER),
        ],
        Kind::Hook => &[Piece::Mass(tiles::HOOK_BAR), Piece::Mass(tiles::HOOK_RAMP)],
        Kind::Shards => &[
            Piece::Mass(tiles::SHARDS_RIGHT),
            Piece::Mass(tiles::SHARDS_LEFT),
            Piece::Mass(tiles::SHARDS_BLOCK),
        ],
        Kind::Spur => &[Piece::Spur],
        Kind::CleftRidge => &[
            Piece::Mass(tiles::RIDGE_SADDLE),
            Piece::Mass(tiles::RIDGE_WEST),
            Piece::Mass(tiles::RIDGE_EAST),
            Piece::Pan(&tiles::CLEFT_FLOOR),
            Piece::Stones(&[
                Stone {
                    at: [0.64, 0.91],
                    half: [0.04, 0.04],
                    foot: 0.0,
                    height: 0.28,
                    crown: 0.0,
                },
                Stone {
                    at: [0.85, 0.87],
                    half: [0.025, 0.03],
                    foot: 0.0,
                    height: 0.18,
                    crown: 0.0,
                },
            ]),
        ],
        Kind::PoolPoint => &[
            Piece::Mass(tiles::POOL_BENCH),
            Piece::Mass(tiles::POOL_SADDLE),
            Piece::Mass(tiles::POOL_NORTH),
            Piece::Mass(tiles::POOL_SOUTH),
            Piece::Water(&[[1.00, 0.65], [0.70, 0.70], [0.70, 0.45], [1.00, 0.45]]),
            // Up to where the seed puts the north butte's wall, foot and water line, on the side.
            Piece::Lip(
                [[1.00, 0.50], [1.00, 0.645_747]],
                [[1.00, 0.50], [1.00, 0.645_025]],
                [1.0, 0.0],
            ),
            Piece::Stones(&[
                Stone {
                    at: [0.28, 0.42],
                    half: [0.035, 0.035],
                    foot: 0.45,
                    height: 0.88,
                    crown: 0.35,
                },
                Stone {
                    at: [0.41, 0.31],
                    half: [0.028, 0.028],
                    foot: 0.45,
                    height: 0.68,
                    crown: 0.35,
                },
            ]),
        ],
        Kind::CappedCrag => &[
            Piece::Mass(tiles::CAPPED_CRAG),
            Piece::Stones(&[Stone {
                at: [0.12, 0.12],
                half: [0.05, 0.05],
                foot: 0.0,
                height: 0.30,
                crown: 0.0,
            }]),
        ],
        Kind::ApronCliff => &[
            Piece::Mass(tiles::APRON),
            Piece::Stones(&[
                Stone {
                    at: [0.92, 0.90],
                    half: [0.04, 0.04],
                    foot: 0.0,
                    height: 0.25,
                    crown: 0.0,
                },
                Stone {
                    at: [0.96, 0.12],
                    half: [0.025, 0.03],
                    foot: 0.0,
                    height: 0.18,
                    crown: 0.0,
                },
            ]),
        ],
        Kind::PointCliff => &[
            Piece::Mass(tiles::POINT),
            Piece::Stones(&[Stone {
                at: [0.12, 0.15],
                half: [0.06, 0.05],
                foot: 0.0,
                height: 0.30,
                crown: 0.0,
            }]),
        ],
        Kind::ShoulderCliff => &[
            Piece::Mass(tiles::SHOULDER),
            Piece::Stones(&[
                Stone {
                    at: [0.90, 0.90],
                    half: [0.05, 0.05],
                    foot: 0.0,
                    height: 0.28,
                    crown: 0.0,
                },
                Stone {
                    at: [0.95, 0.68],
                    half: [0.025, 0.025],
                    foot: 0.0,
                    height: 0.18,
                    crown: 0.0,
                },
            ]),
        ],
        Kind::SlantCliff => &[
            Piece::Mass(tiles::SLANT),
            Piece::Stones(&[Stone {
                at: [0.85, 0.20],
                half: [0.05, 0.05],
                foot: 0.0,
                height: 0.30,
                crown: 0.0,
            }]),
        ],
        Kind::GorgeDam => &[
            Piece::Pinned(tiles::GORGE_NW),
            Piece::Pinned(tiles::GORGE_NE),
            Piece::Pinned(tiles::GORGE_SW),
            Piece::Pinned(tiles::GORGE_SE),
            Piece::Water(&tiles::GORGE_WATER),
            Piece::Lip(
                [[0.22, 1.00], [0.76, 1.00]],
                [[0.1904, 1.00], [0.7896, 1.00]],
                [0.0, 1.0],
            ),
            Piece::Lip(
                [[0.00, 0.35], [0.00, 0.65]],
                [[0.00, 0.313], [0.00, 0.687]],
                [-1.0, 0.0],
            ),
            Piece::Lip(
                [[1.00, 0.38], [1.00, 0.65]],
                [[1.00, 0.343], [1.00, 0.687]],
                [1.0, 0.0],
            ),
            Piece::Dam,
        ],
        Kind::GorgePool => &[
            Piece::Pinned(tiles::GORGE_NW),
            Piece::Pinned(tiles::GORGE_NE),
            Piece::Pinned(tiles::GORGE_SW),
            Piece::Pinned(tiles::GORGE_SE),
            Piece::Water(&tiles::GORGE_WATER),
            Piece::Lip(
                [[0.22, 1.00], [0.76, 1.00]],
                [[0.1904, 1.00], [0.7896, 1.00]],
                [0.0, 1.0],
            ),
            Piece::Lip(
                [[0.00, 0.35], [0.00, 0.65]],
                [[0.00, 0.313], [0.00, 0.687]],
                [-1.0, 0.0],
            ),
            Piece::Lip(
                [[1.00, 0.38], [1.00, 0.65]],
                [[1.00, 0.343], [1.00, 0.687]],
                [1.0, 0.0],
            ),
            Piece::Lip(
                [[0.28, 0.27], [0.72, 0.27]],
                [[0.28, 0.27], [0.72, 0.27]],
                [0.0, -1.0],
            ),
        ],
        Kind::EdgePool => &[
            Piece::Pinned(tiles::EDGE_NORTH),
            Piece::Pinned(tiles::EDGE_SOUTH),
            Piece::Pinned(tiles::EDGE_SADDLE),
            Piece::Water(&[[0.00, 0.40], [0.50, 0.40], [0.50, 0.62], [0.00, 0.62]]),
            Piece::Lip(
                [[0.00, 0.40], [0.00, 0.60]],
                [[0.00, 0.4148], [0.00, 0.60]],
                [-1.0, 0.0],
            ),
        ],
        Kind::Inlet => &[
            Piece::Pinned(tiles::INLET_WEST),
            Piece::Pinned(tiles::INLET_EAST),
            Piece::Water(&[
                [0.20, 0.00],
                [0.80, 0.00],
                [0.70, 0.30],
                [0.50, 0.58],
                [0.35, 0.30],
            ]),
            Piece::Lip(
                [[0.25, 0.00], [0.75, 0.00]],
                [[0.213, 0.00], [0.787, 0.00]],
                [0.0, -1.0],
            ),
        ],
        Kind::PoolBasin => &[
            Piece::Mass(tiles::BASIN_WEST),
            Piece::Mass(tiles::BASIN_NORTH),
            Piece::Mass(tiles::BASIN_EAST),
            Piece::Mass(tiles::BASIN_SOUTH),
            Piece::Water(&[
                [0.24, 0.24],
                [0.34, 0.56],
                [0.42, 0.72],
                [0.56, 0.67],
                [0.72, 0.56],
                [0.70, 0.20],
                [0.45, 0.18],
            ]),
        ],
        Kind::PoolOutlet => &[
            Piece::Mass(tiles::BASIN_WEST),
            Piece::Mass(tiles::BASIN_NORTH),
            Piece::Mass(tiles::BASIN_EAST),
            Piece::Mass(tiles::BASIN_SOUTH_WEST),
            Piece::Mass(tiles::BASIN_SOUTH_EAST),
            Piece::Water(&[
                [0.24, 0.24],
                [0.34, 0.56],
                [0.42, 0.72],
                [0.56, 0.67],
                [0.72, 0.56],
                [0.70, 0.20],
                [0.57, 0.19],
                [0.55, 0.01],
                [0.45, 0.01],
                [0.43, 0.18],
            ]),
            Piece::Lip(
                [[0.45, 0.01], [0.55, 0.01]],
                [[0.45, 0.01], [0.55, 0.01]],
                [0.0, -1.0],
            ),
        ],
        Kind::PoolSill => &[
            Piece::Mass(tiles::BASIN_WEST),
            Piece::Mass(tiles::BASIN_NORTH),
            Piece::Mass(tiles::BASIN_EAST),
            Piece::Mass(tiles::BASIN_SOUTH_WEST),
            Piece::Mass(tiles::BASIN_SOUTH_EAST),
            Piece::Water(&[
                [0.24, 0.24],
                [0.34, 0.56],
                [0.42, 0.72],
                [0.56, 0.67],
                [0.72, 0.56],
                [0.70, 0.20],
                [0.57, 0.19],
                [0.55, 0.01],
                [0.45, 0.01],
                [0.43, 0.18],
            ]),
            Piece::Sill([
                [0.43, 0.0, 0.0],
                [0.43, 0.06, 0.0],
                [0.57, 0.06, 0.0],
                [0.57, 0.0, 0.0],
                [0.44, 0.01, 0.8],
                [0.44, 0.05, 0.8],
                [0.56, 0.05, 0.8],
                [0.56, 0.01, 0.8],
            ]),
        ],
        Kind::MesaRamp => roads::MESA_RAMP,
        Kind::MesaRampTurned => roads::MESA_RAMP_TURNED,
        Kind::MesaStep => roads::MESA_STEP,
        Kind::Shelf => roads::SHELF,
        Kind::BoredWest => roads::BORED_WEST,
        Kind::BoredEast => roads::BORED_EAST,
        Kind::BoredHill => roads::BORED_HILL,
        Kind::Pass => roads::PASS,
        Kind::Corner => roads::CORNER,
        Kind::Peaks => roads::PEAKS,
        Kind::Crest => roads::CREST,
    }
}

/// The plan point of the shares `p` and `q` at height share `t`.
fn point(b: Box3, p: f32, q: f32, t: f32) -> [f32; 3] {
    b.point_at([1.0 - p, t, q])
}

/// How far the end rims stand in from the end feet, as a share of the box's `q` side.
const END_SLOPE: f32 = 0.065;
/// The most the seed moves a wall point across a mesa, as a share of the box's `p` side.
const JITTER: f32 = 0.008;
/// How far a wall's foot and its rim fold back into the rock halfway between two cuts at
/// most, as shares of the box's side. Folds only cut in, so they never narrow a gorge.
const FOOT_FOLD: f32 = 0.05;
const RIM_FOLD: f32 = 0.055;
/// The heights, as shares of the wall's, between which a wall's middle breaks at a knee.
const KNEE: [f32; 2] = [0.3, 0.65];
/// The most a knee leans out toward the unfolded foot, as a share of the way there.
const KNEE_OUT: f32 = 0.35;
/// The plan direction of the sun the wall tones are picked for.
const SUN: [f32; 2] = [0.6, 0.8];
/// How far the seed moves a wall face's tone, on the scale of its cosine to [`SUN`].
const TONE_JITTER: f32 = 0.6;

/// The rock of a wall face, from one that faces the sun to one turned away.
///
/// Local, as no swatch is olive-tan.
const WALL: [Colour; 4] = [
    Colour::hex(0xcc_ae_7c),
    Colour::hex(0xbc_9f_6e),
    Colour::hex(0xb2_8a_66),
    Colour::hex(0xa2_7a_58),
];
/// The olive-brown rock of the tunnel hill (`bored_hill`), its far stand-in (`crest`) and the
/// farther group peak (`peaks`, `0x05F5`), built around [`MOUTH_ROCK`] so every tone snaps to
/// the island palette's dark-olive anchor while keeping facet shading.
const HILL_WALL: [Colour; 4] = [
    Colour::rgb(128, 122, 72),
    Colour::rgb(120, 114, 68),
    MOUTH_ROCK,
    Colour::rgb(96, 88, 52),
];
/// Every level top: an olive.
const TOP: Colour = Colour::hex(0x70_6c_40);
/// The lowest top that is level enough for [`TOP`], as a share of the box height.
const LEVEL: f32 = 0.7;

/// The wall ramp of `kind`.
const fn wall_ramp(kind: Kind) -> &'static [Colour; 4] {
    match kind {
        Kind::BoredHill | Kind::Crest | Kind::Peaks => &HILL_WALL,
        _ => &WALL,
    }
}

/// The most the seed moves an arch's edge along `q`, as a share of the box's side.
const EDGE_JITTER: f32 = 0.004;
/// How much darker the facets along an arch's underside are, on the scale of [`TONE_JITTER`].
const UNDERCUT: f32 = 0.5;

/// The `ramp` tone of a face whose cosine to the sun in plan is `cosine`.
fn wall_tone(cosine: f32, ramp: &[Colour; 4]) -> Colour {
    let [bright, lit, warm, shaded] = *ramp;
    match cosine {
        c if c > 0.6 => bright,
        c if c > -0.3 => lit,
        c if c > -0.7 => warm,
        _ => shaded,
    }
}

impl Piece {
    /// Adds the piece to `m`, when `budget` can pay for it, and says whether it did. A road is
    /// only painted when `whole`: every piece before it, one of which it lies on, is there.
    fn lay(
        self,
        b: Box3,
        rng: &mut Rng,
        budget: &mut Budget,
        m: &mut Model,
        whole: bool,
        ramp: &[Colour; 4],
    ) -> bool {
        match self {
            Self::Road(pr, qr, h) => whole && roads::road(m, budget, b, pr, qr, h),
            _ => m.try_add(budget, self.model(b, rng, ramp)),
        }
    }

    /// The piece's own solids, shaded with `ramp`; a road has none, being painted on the others.
    fn model(self, b: Box3, rng: &mut Rng, ramp: &[Colour; 4]) -> Model {
        match self {
            Self::Mesa(cuts) => mesa(b, cuts, rng),
            Self::Arch(ribs) => arch(b, ribs, rng),
            Self::Mass(mass) => tiles::mass(b, &mass, false, rng),
            Self::Pinned(mass) => tiles::mass(b, &mass, true, rng),
            Self::Pan(ring) => tiles::pan(b, ring),
            Self::Spur => hills::spur(b, rng),
            Self::Water(ring) => features::water(b, ring),
            Self::Lip(foot, top, dir) => features::lip(b, foot, top, dir, rng),
            Self::Stones(stones) => features::stones(b, stones, rng),
            Self::Block(pts) => roads::block_piece(b, &pts, ramp, rng),
            Self::Sill(pts) => roads::sill(b, &pts, rng),
            Self::Road(..) => Model::new(),
            Self::Peak(outline, apex, profile) => roads::peak(b, outline, apex, profile, ramp, rng),
            Self::Dam => roads::dam(b, rng),
        }
    }
}

/// The arch through `ribs`: a caprock top that runs on from the mesas' own, faceted sides and an
/// underside in shaded rock.
fn arch(b: Box3, ribs: &[Rib], rng: &mut Rng) -> Model {
    let mut model = Model::new();
    let edges: Vec<[Column; 2]> = ribs
        .iter()
        .map(
            |&Rib([top_p, top], [low_p, low], [front, back], [low_front, low_back])| {
                [[low_front, front], [low_back, back]].map(|side| {
                    let [q_low, q_top] = side.map(|q| q + rng.range(-EDGE_JITTER, EDGE_JITTER));
                    [point(b, low_p, q_low, low), point(b, top_p, q_top, top)]
                })
            },
        )
        .collect();
    for (i, pair) in edges.windows(2).enumerate() {
        let &[[front0, back0], [front1, back1]] = pair else {
            continue;
        };
        for ([low0, top0], [low1, top1], out) in [(front0, front1, -1.0), (back0, back1, 1.0)] {
            // The diagonals alternate, so the facets do not all lean one way.
            let halves = if i % 2 == 0 {
                [[low0, low1, top0], [low1, top1, top0]]
            } else {
                [[low0, low1, top1], [low0, top1, top0]]
            };
            for (corners, shade) in halves.into_iter().zip([UNDERCUT, 0.0]) {
                rock(corners, [0.0, 0.0, out], shade, &WALL, rng, &mut model);
            }
        }
        let ring = [front0, front1, back1, back0];
        for (ring, out, tones) in [
            (ring.map(|[_, top]| top), 1.0, [TOP; 2]),
            (ring.map(|[low, _]| low), -1.0, [WALL[2], WALL[3]]),
        ] {
            let [a, c, d, e] = ring;
            for (corners, tone) in [[a, c, d], [a, d, e]].into_iter().zip(tones) {
                model.add(facing(&corners, [0.0, out, 0.0]), tone, Look::Flat);
            }
        }
    }
    model.ground(GroundKind::Plain, |colour| colour == TOP.0);
    model
}

/// One side of a cut, or a fold halfway between two: its foot and its rim.
type Column = [[f32; 3]; 2];

/// The point `share` of the way from `a` to `b`.
fn between(a: [f32; 3], b: [f32; 3], share: f32) -> [f32; 3] {
    let [ax, ay, az] = a;
    let [bx, by, bz] = b;
    [
        ax + (bx - ax) * share,
        ay + (by - ay) * share,
        az + (bz - az) * share,
    ]
}

/// The column halfway between `a` and `c`, its foot and rim moved along `axis` by `by`.
fn fold([a, c]: [Column; 2], axis: Axis, [foot, rim]: [f32; 2]) -> Column {
    let ([a_low, a_high], [c_low, c_high]) = (a, c);
    let (mut low, mut high) = (between(a_low, c_low, 0.5), between(a_high, c_high, 0.5));
    for (at, by) in [(&mut low, foot), (&mut high, rim)] {
        if let Some(v) = at.get_mut(axis.index()) {
            *v += by;
        }
    }
    [low, high]
}

/// How deep one fold is, as a share of the deepest: mostly shallow, so the wall keeps some broad
/// planes between its clefts.
fn depth(rng: &mut Rng) -> f32 {
    let share = rng.unit();
    share * share
}

/// The mesa through `cuts`: a folded, faceted wall all round it and a dark top, or one in wall
/// rock where it falls away.
fn mesa(b: Box3, cuts: &[Cut], rng: &mut Rng) -> Model {
    let mut model = Model::new();
    let last = cuts.len().saturating_sub(1);
    let sides: Vec<[Column; 2]> = cuts
        .iter()
        .enumerate()
        .map(|(i, &Cut(q, [lf, lr, rr, rf], top))| {
            let inset = match i {
                0 => END_SLOPE,
                i if i == last => -END_SLOPE,
                _ => 0.0,
            };
            [[lf, lr], [rf, rr]].map(|side| {
                let [foot, rim] = side.map(|p| p + rng.range(-JITTER, JITTER));
                [
                    point(b, foot.clamp(0.0, 1.0), q, 0.0),
                    point(b, rim.clamp(0.0, 1.0), q + inset, top),
                ]
            })
        })
        .collect();
    let [wide, _, long] = b.size();
    for (pair, cut) in sides.windows(2).zip(cuts.windows(2)) {
        let (&[[l0, r0], [l1, r1]], &[near, far]) = (pair, cut) else {
            continue;
        };
        let top_width = (near.1[2] - near.1[1]).min(far.1[2] - far.1[1]);
        // `+p` is `-x`, so the left side folds in along `-x` and the right one along `+x`.
        let mut folded = |ends, inward: f32| {
            let foot = FOOT_FOLD * depth(rng);
            let rim = (RIM_FOLD * depth(rng)).min(top_width * 0.3);
            fold(ends, Axis::X, [foot, rim].map(|by| by * wide * inward))
        };
        let (l, r) = (folded([l0, l1], -1.0), folded([r0, r1], 1.0));
        wall([l0, l, l1], rng, &mut model);
        wall([r1, r, r0], rng, &mut model);
        let level = near.2 >= LEVEL && far.2 >= LEVEL;
        let slope = if level { [TOP; 2] } else { [WALL[1], WALL[2]] };
        // A strip of four triangles between the two rims and their folds.
        let [l0, l, l1, r1, r, r0] = [l0, l, l1, r1, r, r0].map(|[_, rim]| rim);
        for (tone, corners) in [
            (slope[0], [l0, l, r0]),
            (slope[1], [l, r, r0]),
            (slope[0], [l, l1, r]),
            (slope[1], [l1, r1, r]),
        ] {
            model.add(facing(&corners, [0.0, 1.0, 0.0]), tone, Look::Flat);
        }
    }
    // The two end walls: their rims stay straight, as the top ends on them.
    if let (Some(&[l0, r0]), Some(&[l1, r1])) = (sides.first(), sides.last()) {
        for (ends, inward) in [([r0, l0], 1.0), ([l1, r1], -1.0)] {
            let foot = FOOT_FOLD * depth(rng) * long * inward;
            let [a, c] = ends;
            wall([a, fold(ends, Axis::Z, [foot, 0.0]), c], rng, &mut model);
        }
    }
    model.ground(GroundKind::Plain, |colour| colour == TOP.0);
    model
}

/// Adds one stretch of wall through three columns, clockwise round the mesa seen from above: a
/// fan of facets about a knee partway up the middle one.
fn wall([start, middle, end]: [Column; 3], rng: &mut Rng, model: &mut Model) {
    let ([low, high], [mid_low, mid_high], [next_low, next_high]) = (start, middle, end);
    // Square to the wall's foot and away from the mesa, which lies to the foot's right going
    // this way round.
    let out = [next_low[2] - low[2], 0.0, low[0] - next_low[0]];
    let knee = between(mid_low, mid_high, rng.range(KNEE[0], KNEE[1]));
    let knee = between(knee, between(low, next_low, 0.5), rng.range(0.0, KNEE_OUT));
    let ring = [low, mid_low, next_low, next_high, mid_high, high];
    for (&a, &c) in ring.iter().zip(ring.iter().cycle().skip(1)) {
        rock([knee, a, c], out, 0.0, &WALL, rng, model);
    }
}

/// Adds one facet of bare rock that faces `out`, in the `ramp` tone its lie to the sun gives,
/// `shade` darker on the scale of [`TONE_JITTER`].
fn rock(
    corners: [[f32; 3]; 3],
    out: [f32; 3],
    shade: f32,
    ramp: &[Colour; 4],
    rng: &mut Rng,
    model: &mut Model,
) {
    let normal = facet(corners);
    let side = if dot(normal, out) < 0.0 { -1.0 } else { 1.0 };
    let along = normal[0].hypot(normal[2]).max(f32::EPSILON);
    let cosine = side * (normal[0] * SUN[0] + normal[2] * SUN[1]) / along;
    let tone = wall_tone(
        cosine * 0.5 - shade + rng.range(-TONE_JITTER, TONE_JITTER),
        ramp,
    );
    model.add(facing(&corners, out), tone, Look::Flat);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::FitMode;
    use crate::testing::{CheckOpts, check_recipe, recipe_case};

    /// The box most rows fill, or nearly: 512 x 100 x 512 m.
    const TILE: [f32; 3] = [512.0, 100.0, 512.0];

    /// The kinds drawn from runs of cuts.
    const SAMPLES: [Kind; 3] = [Kind::Quartered, Kind::TwinRidge, Kind::NaturalBridge];

    /// Every kind.
    const KINDS: [Kind; 38] = [
        Kind::Quartered,
        Kind::TwinRidge,
        Kind::NaturalBridge,
        Kind::Fork,
        Kind::Headland,
        Kind::Tableland,
        Kind::Horseshoe,
        Kind::Broken,
        Kind::Wedge,
        Kind::PlayaRing,
        Kind::Hook,
        Kind::Shards,
        Kind::Spur,
        Kind::CleftRidge,
        Kind::PoolPoint,
        Kind::CappedCrag,
        Kind::ApronCliff,
        Kind::GorgeDam,
        Kind::GorgePool,
        Kind::EdgePool,
        Kind::Inlet,
        Kind::PointCliff,
        Kind::ShoulderCliff,
        Kind::SlantCliff,
        Kind::PoolBasin,
        Kind::PoolOutlet,
        Kind::PoolSill,
        Kind::MesaRamp,
        Kind::MesaRampTurned,
        Kind::MesaStep,
        Kind::Shelf,
        Kind::BoredWest,
        Kind::BoredEast,
        Kind::BoredHill,
        Kind::Crest,
        Kind::Pass,
        Kind::Corner,
        Kind::Peaks,
    ];

    /// A row's id, kind, seed, the `tris` and `near` of its `shapes.csv` line, and its box.
    type Row = (u32, Kind, u32, (u32, u32), [f32; 3]);

    /// Every row.
    const ROWS: [Row; 65] = [
        (
            0x0479,
            Kind::Quartered,
            0x0479,
            (68, 1),
            [512.0, 100.0, 512.0],
        ),
        (
            0x0484,
            Kind::PoolPoint,
            0x0484,
            (29, 1),
            [448.0, 100.0, 512.0],
        ),
        (
            0x0485,
            Kind::PoolPoint,
            0x0484,
            (24, 0),
            [448.0, 100.0, 512.0],
        ),
        (
            0x048A,
            Kind::TwinRidge,
            0x048A,
            (59, 1),
            [512.0, 100.0, 512.0],
        ),
        (
            0x048B,
            Kind::TwinRidge,
            0x048A,
            (60, 0),
            [496.0, 100.0, 512.0],
        ),
        (0x048C, Kind::Fork, 0x048C, (31, 1), [416.0, 100.0, 464.0]),
        (0x048D, Kind::Fork, 0x048C, (27, 0), [400.0, 100.0, 464.0]),
        (
            0x048E,
            Kind::Quartered,
            0x0479,
            (61, 0),
            [512.0, 100.0, 512.0],
        ),
        (
            0x048F,
            Kind::Headland,
            0x048F,
            (34, 1),
            [448.0, 100.0, 512.0],
        ),
        (
            0x0490,
            Kind::Headland,
            0x048F,
            (31, 0),
            [448.0, 100.0, 512.0],
        ),
        (
            0x0491,
            Kind::Tableland,
            0x0491,
            (55, 1),
            [512.0, 100.0, 448.0],
        ),
        (
            0x0492,
            Kind::Tableland,
            0x0491,
            (34, 0),
            [512.0, 100.0, 440.0],
        ),
        (
            0x0493,
            Kind::Horseshoe,
            0x0493,
            (56, 1),
            [512.0, 100.0, 504.0],
        ),
        (
            0x0494,
            Kind::Horseshoe,
            0x0493,
            (39, 0),
            [512.0, 100.0, 512.0],
        ),
        (
            0x0497,
            Kind::CleftRidge,
            0x0497,
            (42, 1),
            [512.0, 100.0, 424.0],
        ),
        (
            0x0498,
            Kind::CleftRidge,
            0x0497,
            (43, 0),
            [512.0, 100.0, 424.0],
        ),
        (
            0x0499,
            Kind::NaturalBridge,
            0x0499,
            (78, 1),
            [416.0, 100.0, 436.0],
        ),
        (
            0x049A,
            Kind::NaturalBridge,
            0x0499,
            (47, 0),
            [416.0, 100.0, 436.0],
        ),
        (0x049B, Kind::Broken, 0x049B, (47, 1), [512.0, 100.0, 512.0]),
        (0x049C, Kind::Broken, 0x049B, (39, 0), [512.0, 100.0, 512.0]),
        (0x049D, Kind::Wedge, 0x049D, (8, 1), [384.0, 100.0, 224.0]),
        (0x049E, Kind::Wedge, 0x049D, (4, 0), [384.0, 100.0, 224.0]),
        (
            0x04A2,
            Kind::PlayaRing,
            0x04A2,
            (111, 0),
            [1344.0, 87.5, 960.0],
        ),
        (
            0x04A3,
            Kind::PlayaRing,
            0x04A2,
            (55, 0),
            [1344.0, 62.5, 960.0],
        ),
        (
            0x04A4,
            Kind::PlayaRing,
            0x04A2,
            (55, 0),
            [1344.0, 37.5, 960.0],
        ),
        (0x04A5, Kind::Hook, 0x04A5, (66, 0), [832.0, 87.5, 1024.0]),
        (0x04A6, Kind::Hook, 0x04A5, (37, 0), [832.0, 62.5, 1024.0]),
        (
            0x04A7,
            Kind::Shards,
            0x04A7,
            (77, 0),
            [1056.0, 87.5, 1472.0],
        ),
        (0x04A8, Kind::Shards, 0x04A7, (31, 0), [928.0, 62.5, 1472.0]),
        (0x05EF, Kind::Spur, 0x05EF, (6, 1), [24.0, 15.0, 12.0]),
        (0x05F0, Kind::Spur, 0x05EF, (5, 0), [24.0, 15.0, 12.0]),
        (
            0x047A,
            Kind::CappedCrag,
            0x047A,
            (22, 1),
            [448.0, 100.0, 384.0],
        ),
        (
            0x047B,
            Kind::CappedCrag,
            0x047A,
            (19, 0),
            [448.0, 100.0, 384.0],
        ),
        (
            0x047C,
            Kind::ApronCliff,
            0x047C,
            (19, 1),
            [336.0, 100.0, 384.0],
        ),
        (
            0x047D,
            Kind::ApronCliff,
            0x047C,
            (13, 0),
            [320.0, 100.0, 384.0],
        ),
        (
            0x047E,
            Kind::GorgeDam,
            0x047E,
            (70, 1),
            [512.0, 100.0, 512.0],
        ),
        (
            0x047F,
            Kind::GorgePool,
            0x047E,
            (64, 0),
            [512.0, 100.0, 512.0],
        ),
        (
            0x0480,
            Kind::EdgePool,
            0x0480,
            (47, 1),
            [424.99, 100.0, 462.9],
        ),
        (
            0x0481,
            Kind::EdgePool,
            0x0480,
            (40, 0),
            [419.95, 100.0, 462.9],
        ),
        (0x0482, Kind::Inlet, 0x0482, (37, 1), [512.0, 100.0, 512.0]),
        (0x0483, Kind::Inlet, 0x0482, (31, 0), [512.0, 100.0, 480.0]),
        (
            0x0486,
            Kind::PointCliff,
            0x0486,
            (9, 1),
            [256.0, 100.0, 256.0],
        ),
        (
            0x0487,
            Kind::PointCliff,
            0x0486,
            (9, 0),
            [256.0, 100.0, 288.0],
        ),
        (
            0x0488,
            Kind::ShoulderCliff,
            0x0488,
            (13, 1),
            [448.0, 100.0, 512.0],
        ),
        (
            0x0489,
            Kind::ShoulderCliff,
            0x0488,
            (12, 0),
            [448.0, 100.0, 512.0],
        ),
        (
            0x0495,
            Kind::SlantCliff,
            0x0495,
            (15, 1),
            [320.0, 100.0, 256.0],
        ),
        (
            0x0496,
            Kind::SlantCliff,
            0x0495,
            (9, 0),
            [320.0, 100.0, 256.0],
        ),
        (
            0x049F,
            Kind::PoolOutlet,
            0x049F,
            (80, 0),
            [1376.0, 87.5, 1024.0],
        ),
        (
            0x04A0,
            Kind::PoolSill,
            0x049F,
            (36, 0),
            [1344.0, 62.5, 960.0],
        ),
        (
            0x04A1,
            Kind::PoolBasin,
            0x049F,
            (17, 0),
            [1216.0, 37.5, 960.0],
        ),
        (0x05DB, Kind::MesaRamp, 0x05DB, (24, 0), [24.0, 15.0, 20.0]),
        (
            0x05DC,
            Kind::MesaRampTurned,
            0x05DC,
            (24, 0),
            [24.0, 15.0, 20.0],
        ),
        (0x05DD, Kind::MesaStep, 0x05DD, (19, 0), [18.0, 20.0, 12.0]),
        (0x05DE, Kind::Shelf, 0x05DE, (25, 1), [19.5, 20.0, 8.0]),
        (0x05DF, Kind::Shelf, 0x05DE, (14, 0), [18.0, 20.0, 8.0]),
        (0x05E2, Kind::BoredWest, 0x05E2, (59, 1), [18.8, 15.0, 8.0]),
        (0x05E3, Kind::BoredWest, 0x05E2, (26, 0), [18.0, 15.0, 8.0]),
        (0x05E4, Kind::BoredEast, 0x05E4, (59, 1), [18.8, 15.0, 8.0]),
        (0x05E5, Kind::BoredEast, 0x05E4, (26, 0), [18.0, 15.0, 8.0]),
        (0x05E6, Kind::BoredHill, 0x05E6, (22, 1), [8.0, 18.0, 12.0]),
        (0x05E7, Kind::Crest, 0x05E7, (4, 0), [8.0, 6.0, 12.0]),
        (0x05E8, Kind::Pass, 0x05E8, (11, 1), [11.2, 10.0, 4.0]),
        (0x05E9, Kind::Pass, 0x05E8, (8, 0), [9.0, 10.0, 4.0]),
        (0x05EE, Kind::Corner, 0x05EE, (6, 1), [24.0, 15.0, 12.0]),
        (0x05F5, Kind::Peaks, 0x05F5, (12, 0), [16.0, 20.0, 19.5]),
    ];

    /// `kind`'s triangles at `seed`, unstretched: `x` and `z` about the centre.
    fn triangles(kind: Kind, seed: u32) -> Vec<[[f32; 3]; 3]> {
        let site = Site {
            size: TILE,
            seed,
            budget: 780,
        };
        let mut m = Model::new();
        Canyon::build(&Params { kind }, &site, &mut m);
        m.finish_with(TILE, FitMode::Exact)
            .triangles
            .iter()
            .map(|(tri, _)| *tri)
            .collect()
    }

    /// The heights, in shares of the box height, at which the plumb line through the shares `p`
    /// and `q` meets `triangles`.
    fn heights_at(triangles: &[[[f32; 3]; 3]], p: f32, q: f32) -> Vec<f32> {
        let b = Box3::from_size(TILE).expect("a valid box");
        let [x, _, z] = point(b, p, q, 0.0);
        triangles
            .iter()
            .filter_map(|[a, c, d]| {
                let area = (c[0] - a[0]) * (d[2] - a[2]) - (d[0] - a[0]) * (c[2] - a[2]);
                if area.abs() < 1e-3 {
                    return None;
                }
                let u = ((x - a[0]) * (d[2] - a[2]) - (d[0] - a[0]) * (z - a[2])) / area;
                let v = ((c[0] - a[0]) * (z - a[2]) - (x - a[0]) * (c[2] - a[2])) / area;
                (u >= 0.0 && v >= 0.0 && u + v <= 1.0)
                    .then(|| (a[1] + u * (c[1] - a[1]) + v * (d[1] - a[1])) / TILE[1])
            })
            .collect()
    }

    /// The top of the rock at the shares `p` and `q`, in shares of the box height.
    fn height_at(triangles: &[[[f32; 3]; 3]], p: f32, q: f32) -> f32 {
        heights_at(triangles, p, q).into_iter().fold(0.0, f32::max)
    }

    #[test]
    fn canyon_fills_its_box_within_its_budget() {
        let cases = [
            recipe_case("quartered", "{ kind = \"quartered\" }"),
            recipe_case("twin_ridge", "{ kind = \"twin_ridge\" }"),
            recipe_case("natural_bridge", "{ kind = \"natural_bridge\" }"),
            recipe_case("fork", "{ kind = \"fork\" }"),
            recipe_case("headland", "{ kind = \"headland\" }"),
            recipe_case("tableland", "{ kind = \"tableland\" }"),
            recipe_case("horseshoe", "{ kind = \"horseshoe\" }"),
            recipe_case("broken", "{ kind = \"broken\" }"),
            recipe_case("wedge", "{ kind = \"wedge\" }"),
            recipe_case("playa_ring", "{ kind = \"playa_ring\" }"),
            recipe_case("hook", "{ kind = \"hook\" }"),
            recipe_case("shards", "{ kind = \"shards\" }"),
            recipe_case("spur", "{ kind = \"spur\" }"),
            recipe_case("cleft_ridge", "{ kind = \"cleft_ridge\" }"),
            recipe_case("pool_point", "{ kind = \"pool_point\" }"),
            recipe_case("capped_crag", "{ kind = \"capped_crag\" }"),
            recipe_case("apron_cliff", "{ kind = \"apron_cliff\" }"),
            recipe_case("gorge_dam", "{ kind = \"gorge_dam\" }"),
            recipe_case("gorge_pool", "{ kind = \"gorge_pool\" }"),
            recipe_case("edge_pool", "{ kind = \"edge_pool\" }"),
            recipe_case("inlet", "{ kind = \"inlet\" }"),
            recipe_case("point_cliff", "{ kind = \"point_cliff\" }"),
            recipe_case("shoulder_cliff", "{ kind = \"shoulder_cliff\" }"),
            recipe_case("slant_cliff", "{ kind = \"slant_cliff\" }"),
            recipe_case("pool_basin", "{ kind = \"pool_basin\" }"),
            recipe_case("pool_outlet", "{ kind = \"pool_outlet\" }"),
            recipe_case("pool_sill", "{ kind = \"pool_sill\" }"),
            recipe_case("mesa_ramp", "{ kind = \"mesa_ramp\" }"),
            recipe_case("mesa_ramp_turned", "{ kind = \"mesa_ramp_turned\" }"),
            recipe_case("mesa_step", "{ kind = \"mesa_step\" }"),
            recipe_case("shelf", "{ kind = \"shelf\" }"),
            recipe_case("bored_west", "{ kind = \"bored_west\" }"),
            recipe_case("bored_east", "{ kind = \"bored_east\" }"),
            recipe_case("bored_hill", "{ kind = \"bored_hill\" }"),
            recipe_case("crest", "{ kind = \"crest\" }"),
            recipe_case("pass", "{ kind = \"pass\" }"),
            recipe_case("corner", "{ kind = \"corner\" }"),
            recipe_case("peaks", "{ kind = \"peaks\" }"),
        ];
        check_recipe::<Canyon>(
            &cases,
            &ROWS.map(|(_, _, _, budget, _)| budget),
            CheckOpts {
                fit: FitMode::Exact,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn the_cliff_kinds_differ_from_each_other() {
        let kinds = [
            Kind::CleftRidge,
            Kind::CappedCrag,
            Kind::ApronCliff,
            Kind::PointCliff,
            Kind::ShoulderCliff,
            Kind::SlantCliff,
        ];
        for (i, &a) in kinds.iter().enumerate() {
            for &b in kinds.iter().skip(i + 1) {
                assert_ne!(triangles(a, 7), triangles(b, 7), "{a:?} draws {b:?}");
            }
        }
    }

    #[test]
    fn every_row_fills_its_box_unstretched() {
        for (id, kind, seed, (tris, near), size) in ROWS {
            let site = Site {
                size,
                seed,
                budget: budget(tris, near),
            };
            let mut m = Model::new();
            Canyon::build(&Params { kind }, &site, &mut m);
            // Unstretched, so the tables alone fill the box.
            let mesh = m.finish_with(size, FitMode::Exact);
            let corners = || mesh.triangles.iter().flat_map(|(tri, _)| tri);
            let [width, height, length] = size;
            for (axis, lo, hi, slack) in [
                // Neighbouring tiles meet on the sides, so the plan is exact.
                (0, -width / 2.0, width / 2.0, 0.001),
                (1, 0.0, height, height * 0.015),
                (2, -length / 2.0, length / 2.0, 0.001),
            ] {
                let low = corners().map(|c| c[axis]).fold(f32::MAX, f32::min);
                let high = corners().map(|c| c[axis]).fold(f32::MIN, f32::max);
                assert!(
                    (low - lo).abs() <= slack && (high - hi).abs() <= slack,
                    "{id:#06X} {kind:?} axis {axis}: {low}..{high} of {lo}..{hi}"
                );
            }
        }
    }

    #[test]
    fn every_row_can_pay_for_every_piece() {
        for (id, kind, seed, (tris, near), _) in ROWS {
            let budget = budget(tris, near);
            let count = |budget| {
                let site = Site {
                    size: TILE,
                    seed,
                    budget,
                };
                let mut m = Model::new();
                Canyon::build(&Params { kind }, &site, &mut m);
                m.finish_with(TILE, FitMode::Exact).triangles.len()
            };
            assert_eq!(
                count(budget),
                count(100_000),
                "{id:#06X} drops a piece of {kind:?} at {budget}"
            );
        }
    }

    /// Twice the plan area of the ring or triangle `corners`, without its sign.
    fn area(corners: &[[f32; 3]]) -> f32 {
        corners
            .iter()
            .zip(corners.iter().cycle().skip(1))
            .map(|(a, c)| a[0] * c[2] - c[0] * a[2])
            .sum::<f32>()
            .abs()
    }

    #[test]
    fn every_mass_has_a_whole_roof() {
        let b = Box3::from_size(TILE).expect("a valid box");
        for kind in KINDS {
            for seed in (0..200).chain(ROWS.map(|(_, _, seed, ..)| seed)) {
                let mut rng = Rng::new(seed, "rock");
                for piece in pieces(kind) {
                    let Piece::Mass(mass) = piece else {
                        piece.model(b, &mut rng, wall_ramp(kind));
                        continue;
                    };
                    let ring = tiles::walls(b, mass, false, &mut rng, &mut Model::new());
                    let roof = tiles::roof_triangles(&ring);
                    let covered: f32 = roof.iter().map(|tri| area(tri)).sum();
                    let whole = area(&ring);
                    assert!(
                        (covered - whole).abs() < 0.005 * whole,
                        "{kind:?} at seed {seed} roofs {covered} of {whole}"
                    );
                }
            }
        }
    }

    #[test]
    fn pans_lie_flat() {
        for kind in [Kind::Horseshoe, Kind::PlayaRing, Kind::CleftRidge] {
            let site = Site {
                size: TILE,
                seed: 7,
                budget: 2000,
            };
            let mut m = Model::new();
            Canyon::build(&Params { kind }, &site, &mut m);
            let mesh = m.finish_with(TILE, FitMode::Exact);
            let heights: Vec<f32> = mesh
                .triangles
                .iter()
                .zip(&mesh.corner_colours)
                .filter(|(_, corners)| corners[0] == tiles::PLAYA.0)
                .flat_map(|((tri, _), _)| tri.map(|c| c[1]))
                .collect();
            assert!(!heights.is_empty(), "{kind:?} has no pan");
            assert!(
                heights.iter().all(|&y| y < 0.03 * TILE[1]),
                "{kind:?}'s pan stands up: {heights:?}"
            );
        }
    }

    #[test]
    fn inlet_water_lies_level() {
        let site = Site {
            size: TILE,
            seed: 7,
            budget: 2000,
        };
        let mut m = Model::new();
        Canyon::build(
            &Params {
                kind: Kind::PoolPoint,
            },
            &site,
            &mut m,
        );
        let mesh = m.finish_with(TILE, FitMode::Exact);
        let heights: Vec<f32> = mesh
            .triangles
            .iter()
            .zip(&mesh.corner_colours)
            .filter(|(_, corners)| corners[0] == swatch::WATER.0)
            .flat_map(|((tri, _), _)| tri.map(|c| c[1]))
            .collect();
        let first = heights.first().copied().expect("the inlet has water");
        assert!(
            heights.iter().all(|&y| (y - first).abs() < 1e-3),
            "{heights:?}"
        );
    }

    /// A triangle's corners as shares `[p, q, h]` of the box.
    fn shares(tri: &[[f32; 3]; 3]) -> [[f32; 3]; 3] {
        tri.map(|[x, y, z]| [0.5 - x / TILE[0], z / TILE[2] + 0.5, y / TILE[1]])
    }

    /// Whether the axis segment from `from` to `to` (shares `[p, q, h]`) meets triangle
    /// `tri` (Möller-Trumbore, in share space).
    fn crosses_axis(tri: &[[f32; 3]; 3], from: [f32; 3], to: [f32; 3]) -> bool {
        let sub = |a: [f32; 3], c: [f32; 3]| [a[0] - c[0], a[1] - c[1], a[2] - c[2]];
        let cross = |a: [f32; 3], c: [f32; 3]| {
            [
                a[1] * c[2] - a[2] * c[1],
                a[2] * c[0] - a[0] * c[2],
                a[0] * c[1] - a[1] * c[0],
            ]
        };
        let dot3 = |a: [f32; 3], c: [f32; 3]| a[0] * c[0] + a[1] * c[1] + a[2] * c[2];
        let dir = sub(to, from);
        let (e1, e2) = (sub(tri[1], tri[0]), sub(tri[2], tri[0]));
        let pvec = cross(dir, e2);
        let det = dot3(e1, pvec);
        if det.abs() < 1e-12 {
            return false;
        }
        let inv = 1.0 / det;
        let tvec = sub(from, tri[0]);
        let u = dot3(tvec, pvec) * inv;
        if !(0.0..=1.0).contains(&u) {
            return false;
        }
        let qvec = cross(tvec, e1);
        let v = dot3(dir, qvec) * inv;
        if v < 0.0 || u + v > 1.0 {
            return false;
        }
        let t = dot3(e2, qvec) * inv;
        (0.0..=1.0).contains(&t)
    }

    #[test]
    fn the_bores_are_open() {
        // (kind, seed, axis ends): the bore's centreline, left open all the way through.
        // A road runs along a bore's floor without crossing its centreline.
        for (kind, seed, from, to) in [
            (
                Kind::BoredWest,
                0x05E2,
                [0.365, 0.0, 0.77],
                [0.365, 1.0, 0.77],
            ),
            (
                Kind::BoredEast,
                0x05E4,
                [0.635, 0.0, 0.77],
                [0.635, 1.0, 0.77],
            ),
            (Kind::BoredHill, 0x05E6, [0.0, 0.5, 0.17], [1.0, 0.5, 0.17]),
        ] {
            for s in [seed, 1, 7] {
                for tri in triangles(kind, s) {
                    let sh = shares(&tri);
                    assert!(
                        !crosses_axis(&sh, from, to),
                        "{kind:?} at seed {s} crosses its bore with {tri:?} ({sh:?})"
                    );
                }
            }
        }
    }

    #[test]
    fn roads_lie_level_and_marked() {
        for kind in [
            Kind::MesaRamp,
            Kind::MesaRampTurned,
            Kind::MesaStep,
            Kind::Shelf,
            Kind::BoredWest,
            Kind::BoredEast,
            Kind::Pass,
        ] {
            let site = Site {
                size: TILE,
                seed: 7,
                budget: 2000,
            };
            let mut m = Model::new();
            Canyon::build(&Params { kind }, &site, &mut m);
            let mesh = m.finish_with(TILE, FitMode::Exact);
            let table: Vec<_> = mesh.materials.slots().copied().collect();
            let mut roads = 0;
            for (i, (tri, _)) in mesh.triangles.iter().enumerate() {
                if table[usize::from(mesh.material_slot(i))].ground != GroundKind::Tarmac {
                    continue;
                }
                roads += 1;
                assert_eq!(
                    mesh.corner_colours[i][0],
                    swatch::ROAD.0,
                    "{kind:?} road colour"
                );
                let ys = tri.map(|c| c[1]);
                assert!(
                    ys.iter().all(|&y| (y - ys[0]).abs() < 1e-3),
                    "{kind:?} road not level: {ys:?}"
                );
            }
            assert!(roads >= 2, "{kind:?} road triangles");
            assert_eq!(roads, mesh.decals, "{kind:?} roads are decals");
        }
    }

    #[test]
    fn flush_side_walls_stay_on_their_sides_and_straight() {
        const SQUARE: Mass = Mass {
            fold: 1.0,
            capped: true,
            flush: true,
            cols: &[
                tiles::Col([0.0, 0.0], [0.0, 0.0], 1.0),
                tiles::Col([0.0, 1.0], [0.0, 1.0], 1.0),
                tiles::Col([1.0, 1.0], [1.0, 1.0], 1.0),
                tiles::Col([1.0, 0.0], [1.0, 0.0], 1.0),
            ],
        };
        let b = Box3::from_size(TILE).expect("a valid box");
        for seed in 0..20 {
            let mut rng = Rng::new(seed, "rock");
            let ring = tiles::walls(b, &SQUARE, false, &mut rng, &mut Model::new());
            let want =
                [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]].map(|[p, q]| point(b, p, q, 1.0));
            assert_eq!(ring, want, "seed {seed}");
        }
    }

    #[test]
    fn ramps_rise_to_a_cliff() {
        for (kind, low, high) in [
            (Kind::Wedge, [0.12, 0.10], [0.85, 0.50]),
            (Kind::Hook, [0.12, 0.05], [0.92, 0.20]),
        ] {
            for seed in [1, 7, 0x049D] {
                let tris = triangles(kind, seed);
                let [foot, top] = [low, high].map(|[p, q]| height_at(&tris, p, q));
                assert!(foot > 0.0 && foot < 0.35, "{kind:?} starts {foot} high");
                assert!(top > 0.85, "{kind:?} ends {top} high");
            }
        }
    }

    #[test]
    fn gorges_stay_open() {
        let gaps: [(Kind, [f32; 2]); 20] = [
            (Kind::Quartered, [0.505, 0.25]),
            (Kind::Quartered, [0.495, 0.83]),
            (Kind::Quartered, [0.25, 0.515]),
            (Kind::TwinRidge, [0.415, 0.52]),
            (Kind::TwinRidge, [0.405, 0.86]),
            (Kind::NaturalBridge, [0.61, 0.40]),
            (Kind::Fork, [0.545, 0.65]),
            (Kind::Fork, [0.85, 0.20]),
            (Kind::Headland, [0.80, 0.20]),
            (Kind::Tableland, [0.12, 0.15]),
            (Kind::Tableland, [0.90, 0.10]),
            (Kind::Horseshoe, [0.07, 0.10]),
            (Kind::Horseshoe, [0.90, 0.10]),
            (Kind::Broken, [0.27, 0.34]),
            (Kind::Broken, [0.45, 0.75]),
            (Kind::Wedge, [0.10, 0.70]),
            (Kind::PlayaRing, [0.26, 0.73]),
            (Kind::Hook, [0.30, 0.45]),
            (Kind::Shards, [0.712, 0.45]),
            (Kind::Shards, [0.20, 0.40]),
        ];
        for seed in [1, 7, 0x0479] {
            for (kind, [p, q]) in gaps {
                let top = height_at(&triangles(kind, seed), p, q);
                assert!(
                    top < 0.3,
                    "{kind:?} has rock {top} high in its gorge at {p}, {q}"
                );
            }
        }
    }

    /// The longest run of open ground along `share`, as a share of the box's side.
    fn widest_gap(tris: &[[[f32; 3]; 3]], at: impl Fn(f32) -> [f32; 2]) -> f32 {
        const STEPS: u16 = 200;
        let (mut run, mut widest) = (0u16, 0u16);
        for i in 0..STEPS {
            let [p, q] = at((f32::from(i) + 0.5) / f32::from(STEPS));
            run = if heights_at(tris, p, q).is_empty() {
                run + 1
            } else {
                0
            };
            widest = widest.max(run);
        }
        f32::from(widest) / f32::from(STEPS)
    }

    #[test]
    fn no_gorge_pinches_shut_at_the_ground() {
        const LEAST: f32 = 0.045;
        for (kind, seed) in [(Kind::Quartered, 0x0479), (Kind::TwinRidge, 0x048A)] {
            let tris = triangles(kind, seed);
            for i in 1..40u16 {
                let q = f32::from(i) / 40.0;
                // From the middle of one mesa to the middle of the next.
                let gap = widest_gap(&tris, |s| [0.2 + s * 0.4, q]) * 0.4;
                assert!(gap >= LEAST, "{kind:?}'s long gorge is {gap} wide at q {q}");
            }
        }
        let tris = triangles(Kind::Quartered, 0x0479);
        for i in 0..=10u16 {
            let p = 0.1 + f32::from(i) * 0.025;
            let gap = widest_gap(&tris, |s| [p, 0.3 + s * 0.4]) * 0.4;
            assert!(gap >= LEAST, "the cross gorge is {gap} wide at p {p}");
        }
    }

    /// Seen from its end, each long-gorged tile shows sky between its tops all the way through.
    #[test]
    fn the_end_view_shows_open_notches() {
        for (kind, seed, notch, wide) in [
            (Kind::Quartered, 0x0479, [0.44, 0.60], 0.12),
            (Kind::TwinRidge, 0x048A, [0.34, 0.49], 0.12),
            (Kind::TwinRidge, 0x048A, [0.66, 0.77], 0.04),
        ] {
            let tris = triangles(kind, seed);
            let [from, to] = notch;
            let open = (0..50u16)
                .map(|i| from + (to - from) * (f32::from(i) + 0.5) / 50.0)
                .filter(|&p| {
                    (0..50u16).all(|j| height_at(&tris, p, (f32::from(j) + 0.5) / 50.0) < 0.75)
                })
                .count();
            let share = f32::from(u16::try_from(open).expect("at most 50")) / 50.0;
            let open = share * (to - from);
            assert!(open >= wide, "{kind:?}'s notch at {notch:?} is {open} wide");
        }
    }

    #[test]
    fn walls_are_broken_into_facets_of_every_tone() {
        for (kind, seed) in SAMPLES.into_iter().zip([0x0479, 0x048A, 0x0499]) {
            let site = Site {
                size: TILE,
                seed,
                budget: 590,
            };
            let mut m = Model::new();
            Canyon::build(&Params { kind }, &site, &mut m);
            let mesh = m.finish_with(TILE, FitMode::Exact);
            for tone in WALL {
                let faces = mesh
                    .corner_colours
                    .iter()
                    .filter(|corners| corners[0] == tone.0)
                    .count();
                assert!(faces >= 10, "{kind:?} draws {tone:?} on {faces} faces");
            }
        }
    }

    #[test]
    fn the_long_gorged_tiles_are_mostly_rock() {
        const SIDE: u16 = 40;
        for kind in [Kind::Quartered, Kind::TwinRidge] {
            let tris = triangles(kind, 7);
            let share = |i: u16| (f32::from(i) + 0.5) / f32::from(SIDE);
            let high = (0..SIDE)
                .flat_map(|i| (0..SIDE).map(move |j| (share(i), share(j))))
                .filter(|&(p, q)| height_at(&tris, p, q) > 0.5)
                .count();
            let cover =
                f64::from(u32::try_from(high).expect("a small count")) / f64::from(SIDE * SIDE);
            assert!(
                cover > 0.5,
                "{kind:?} stands over half height on only {cover}"
            );
        }
    }

    #[test]
    fn the_natural_bridge_spans_a_gap() {
        let tris = triangles(Kind::NaturalBridge, 0x0499);
        for p in [0.53, 0.605, 0.68] {
            let top = height_at(&tris, p, 0.64);
            assert!(top > 0.9, "the deck is {top} high at {p}");
        }
        let under = heights_at(&tris, 0.605, 0.64);
        assert!(
            under.iter().all(|&t| !(0.05..0.80).contains(&t)),
            "something stands under the span: {under:?}"
        );
    }

    /// The gap between the two buttes at the bridge, as shares of `p`.
    const GAP: [f32; 2] = [0.52, 0.69];

    /// The bridge's underside and top at the share `s` of the way over its gap, at `q`; `None`
    /// where `q` lies off the bridge.
    fn bridge_at(tris: &[[[f32; 3]; 3]], s: f32, q: f32) -> Option<[f32; 2]> {
        let heights = heights_at(tris, GAP[0] + s * (GAP[1] - GAP[0]), q);
        let low = heights.iter().copied().reduce(f32::min)?;
        Some([low, heights.into_iter().fold(low, f32::max)])
    }

    #[test]
    fn films_can_fly_under_the_natural_bridge() {
        for seed in [1, 7, 0x0499] {
            let tris = triangles(Kind::NaturalBridge, seed);
            for i in 0..=20u16 {
                let s = 0.25 + f32::from(i) / 40.0;
                for j in 0..=40u16 {
                    let q = 0.55 + f32::from(j) / 200.0;
                    if let Some([under, _]) = bridge_at(&tris, s, q) {
                        assert!(under >= 0.75, "rock hangs to {under} at {s}, {q}");
                    }
                }
            }
        }
    }

    #[test]
    fn the_natural_bridge_is_a_worn_arch_not_a_beam() {
        for seed in [1, 7, 0x0499] {
            let tris = triangles(Kind::NaturalBridge, seed);
            let at = |s| bridge_at(&tris, s, 0.655).expect("the bridge crosses its gap");
            let spans: Vec<[f32; 2]> = (2..=18u16).map(|i| at(f32::from(i) / 20.0)).collect();
            let thick = |[under, top]: [f32; 2]| top - under;
            let thinnest = spans.iter().copied().map(thick).fold(1.0, f32::min);
            let (Some(&left), Some(&right)) = (spans.first(), spans.last()) else {
                panic!("no spans");
            };
            for end in [left, right] {
                assert!(
                    thick(end) > 4.0 * thinnest,
                    "{end:?} does not swell from {thinnest}"
                );
            }
            // Curved all the way: no two neighbouring stretches of the underside are level.
            let unders = [0.1, 0.25, 0.5, 0.75, 0.9].map(|s| at(s)[0]);
            for (a, b) in unders.iter().zip(unders.iter().skip(1)) {
                assert!((a - b).abs() > 0.03, "level at {unders:?}");
            }
            let tops = spans.iter().map(|&[_, top]| top);
            let (low, high) = tops.fold((1.0, 0.0), |(low, high): (f32, f32), top| {
                (low.min(top), high.max(top))
            });
            assert!(high - low > 0.03, "the top is ruled: {low} to {high}");
            // Ragged in plan: wide at the buttes and narrow between them.
            let width = |s| {
                let on = (0..200u16)
                    .filter(|&j| bridge_at(&tris, s, 0.55 + f32::from(j) / 1000.0).is_some());
                on.count()
            };
            let waist = width(0.5);
            for s in [0.1, 0.9] {
                assert!(width(s) * 2 > waist * 3, "{} at {s}, {waist}", width(s));
            }
        }
    }

    #[test]
    fn the_floor_budget_drops_nothing() {
        let drawn = |kind, budget| {
            let mut m = Model::new();
            let site = Site {
                size: TILE,
                seed: 7,
                budget,
            };
            Canyon::build(&Params { kind }, &site, &mut m);
            m.finish_with(TILE, FitMode::Exact).triangles.len()
        };
        for kind in KINDS {
            assert_eq!(drawn(kind, Canyon::FLOOR), drawn(kind, 100_000), "{kind:?}");
        }
    }

    #[test]
    fn the_floor_budget_keeps_every_mesa() {
        for kind in SAMPLES {
            let mut m = Model::new();
            let site = Site {
                size: TILE,
                seed: 7,
                budget: Canyon::FLOOR,
            };
            Canyon::build(&Params { kind }, &site, &mut m);
            let tris: Vec<_> = m
                .finish_with(TILE, FitMode::Exact)
                .triangles
                .iter()
                .map(|(tri, _)| *tri)
                .collect();
            for piece in pieces(kind) {
                let Piece::Mesa(drawn) = piece else {
                    continue;
                };
                let Cut(q, [_, left, right, _], top) = drawn[drawn.len() / 2];
                let p = f32::midpoint(left, right);
                if top > 0.5 {
                    assert!(
                        height_at(&tris, p, q) > 0.5,
                        "{kind:?} drops the mesa at {p}, {q}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_seed_moves_the_jitter_only() {
        let b = Box3::from_size(TILE).expect("a valid box");
        for kind in KINDS {
            assert_ne!(
                triangles(kind, 1),
                triangles(kind, 2),
                "{kind:?}: the seed changes nothing"
            );
            // A road is painted on the others, so it has no geometry of its own.
            for piece in pieces(kind)
                .iter()
                .filter(|piece| !matches!(piece, Piece::Road(..)))
            {
                // Each piece alone: the middle of its plan and its height.
                let [one, two] = [1, 2].map(|seed| {
                    let m = piece.model(b, &mut Rng::new(seed, "rock"), wall_ramp(kind));
                    let bounds = m.bounds().expect("a piece has geometry");
                    let (lo, hi) = (bounds.min(), bounds.max());
                    [
                        f32::midpoint(lo[0], hi[0]),
                        f32::midpoint(lo[2], hi[2]),
                        hi[1],
                    ]
                });
                assert!(
                    (one[0] - two[0]).hypot(one[1] - two[1]) < 0.03 * TILE[0],
                    "{piece:?} wanders from {one:?} to {two:?}"
                );
                assert!((one[2] - two[2]).abs() < 1e-3, "{piece:?} changes height");
            }
        }
    }

    #[test]
    fn bored_hill_and_crest_use_the_hill_ramp() {
        let colours = |kind, seed| {
            let site = Site {
                size: TILE,
                seed,
                budget: 590,
            };
            let mut m = Model::new();
            Canyon::build(&Params { kind }, &site, &mut m);
            let mesh = m.finish_with(TILE, FitMode::Exact);
            mesh.corner_colours
                .iter()
                .map(|c| Colour(c[0]))
                .collect::<Vec<_>>()
        };
        for (kind, seed) in [
            (Kind::BoredHill, 0x05E6),
            (Kind::Crest, 0x05E7),
            (Kind::Peaks, 0x05F5),
        ] {
            let drawn = colours(kind, seed);
            let hill_tones = HILL_WALL.iter().filter(|tone| drawn.contains(tone)).count();
            assert!(
                hill_tones >= 2,
                "{kind:?} uses only {hill_tones} tones from HILL_WALL"
            );
            for tone in WALL {
                assert!(!drawn.contains(&tone), "{kind:?} still draws WALL {tone:?}");
            }
        }
        for (kind, seed) in [(Kind::BoredWest, 0x05E2), (Kind::Corner, 0x05EE)] {
            let drawn = colours(kind, seed);
            assert!(
                WALL.iter().any(|tone| drawn.contains(tone)),
                "{kind:?} no longer draws WALL"
            );
            for tone in HILL_WALL {
                assert!(!drawn.contains(&tone), "{kind:?} drew HILL_WALL {tone:?}");
            }
        }
    }
}
