//! A flat colour among pre-shaded faces: the modern look shades it with its neighbours.

use std::collections::HashMap;

use crate::contracts::shape::{
    VERTEX_FLAG_BLOCK, VERTEX_FLAG_DISC, VERTEX_FLAG_LINE, VERTEX_FLAG_PRESHADED,
};
use crate::hash::FxBuild;
use crate::sod::tessellate::{WeldKey, quantize_weld_key};
use crate::sod::vm::RawPolygon;

/// The master palette's runs of shades of one colour that a ramp may start in, as `[first, last]`
/// entries; the bounds of `RAMP_RUNS` in `stunt-render`'s `mode13h.wgsl`.
pub const PALETTE_RUNS: [[u8; 2]; 16] = [
    [0, 15],
    [16, 29],
    [30, 31],
    [32, 63],
    [64, 95],
    [96, 127],
    [128, 128],
    [129, 135],
    [136, 143],
    [144, 151],
    [152, 159],
    [160, 167],
    [168, 191],
    [192, 199],
    [200, 203],
    [224, 238],
];

/// The flags of the polygons that never join a ramp: lit already, or no filled polygon.
const OTHER: u8 = VERTEX_FLAG_PRESHADED | VERTEX_FLAG_LINE | VERTEX_FLAG_DISC | VERTEX_FLAG_BLOCK;

/// The ramps remembered per edge, which bounds the work on a stream that piles polygons on one.
const RAMPS_PER_EDGE: usize = 4;

/// An edge by its ends' position bits, the lesser first.
type Edge = [[u32; 3]; 2];

/// The edges of `polygon` between neighbouring corners, those of no length left out.
fn edges(polygon: &RawPolygon) -> impl Iterator<Item = Edge> + '_ {
    let bits = |v: &[f32; 3]| v.map(f32::to_bits);
    let corners = &polygon.vertices;
    corners
        .iter()
        .zip(corners.iter().cycle().skip(1))
        .map(move |(a, b)| (bits(a), bits(b)))
        .filter(|(a, b)| a != b)
        .map(|(a, b)| [a.min(b), a.max(b)])
}

/// The weld keys of the corners of `polygon`, as tessellation keys them.
fn weld_keys(polygon: &RawPolygon) -> impl Iterator<Item = WeldKey> + '_ {
    polygon.vertices.iter().enumerate().map(|(corner, v)| {
        let palette_index = polygon
            .vertex_shade
            .get(corner)
            .map_or(polygon.palette_index, |&shade| shade.to_be_bytes()[0]);
        quantize_weld_key(v, &polygon.normal, palette_index, polygon.flags)
    })
}

/// Whether `colour` is a shade of `ramp`'s own paint: on the ramp, and in the palette run its
/// first entry is in, since a long ramp runs on into the next colour.
fn holds(ramp: [u8; 2], colour: u8) -> bool {
    let [lo, hi] = ramp;
    (lo..=hi).contains(&colour)
        && PALETTE_RUNS
            .iter()
            .any(|&[first, last]| (first..=last).contains(&lo) && colour <= last)
}

/// Gives a filled polygon drawn in an `OP_COLOR` colour the ramp of a pre-shaded polygon it shares
/// an edge with, and its mark, where the colour is a shade of that ramp: the shape's author picked
/// one shade of its neighbours' paint, so a light of its own would set it apart (#3936). Of the
/// ramps on its edges, up to [`RAMPS_PER_EDGE`] each, it takes the shortest.
///
/// A polygon with a corner of the same position, normal, colour and flags as one shaded otherwise
/// is left as it is, even in a shape whose polygons do not weld, so no vertex carries two kinds of
/// shading and no filled polygon's weld changes.
pub(crate) fn join_neighbours_ramps(polygons: &mut [RawPolygon]) {
    let mut ramps: HashMap<Edge, Vec<[u8; 2]>, FxBuild> = HashMap::default();
    for polygon in polygons.iter() {
        let Some(ramp) = polygon.ramp else { continue };
        for edge in edges(polygon) {
            let held = ramps.entry(edge).or_default();
            if held.len() < RAMPS_PER_EDGE && !held.contains(&ramp) {
                held.push(ramp);
            }
        }
    }
    if ramps.is_empty() {
        return;
    }
    let mut joins: Vec<Option<[u8; 2]>> = polygons
        .iter()
        .map(|polygon| {
            if polygon.flags & OTHER != 0 || polygon.vertices.len() < 3 {
                return None;
            }
            edges(polygon)
                .filter_map(|edge| ramps.get(&edge))
                .flatten()
                .copied()
                .filter(|&ramp| holds(ramp, polygon.palette_index))
                .min_by_key(|&[lo, hi]| (hi.saturating_sub(lo), lo))
        })
        .collect();

    // Each weld key's shading, and the keys that two shadings meet at.
    let mut shading: HashMap<WeldKey, Option<[u8; 2]>, FxBuild> = HashMap::default();
    let mut mixed: Vec<WeldKey> = Vec::new();
    // The polygons to be joined at each weld key.
    let mut at: HashMap<WeldKey, Vec<usize>, FxBuild> = HashMap::default();
    for (number, (polygon, &join)) in polygons.iter().zip(&joins).enumerate() {
        let ramp = join.or(polygon.ramp);
        for key in weld_keys(polygon) {
            if *shading.entry(key).or_insert(ramp) != ramp {
                mixed.push(key);
            }
            if join.is_some() {
                at.entry(key).or_default().push(number);
            }
        }
    }
    // A polygon that stays unjoined makes every key of its own a mixed one.
    while let Some(key) = mixed.pop() {
        for number in at.remove(&key).into_iter().flatten() {
            if let Some(join) = joins.get_mut(number)
                && join.take().is_some()
                && let Some(polygon) = polygons.get(number)
            {
                mixed.extend(weld_keys(polygon));
            }
        }
    }

    for (polygon, join) in polygons.iter_mut().zip(joins) {
        if join.is_some() {
            polygon.ramp = join;
            polygon.flags |= VERTEX_FLAG_PRESHADED;
        }
    }
}
