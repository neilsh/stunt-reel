//! Ties between the faces of different placements that lie in one plane, which the modern
//! look's float depth does not settle
//! (`docs/adr/0082-the-modern-look-takes-32-bit-depth.md`).

use std::collections::{BTreeMap, BTreeSet, HashSet};

use glam::{DVec2, DVec3, IVec3};
use stunt_core::contracts::{
    NodeId, NodeKind, SodModelIr, VERTEX_FLAG_DISC, VERTEX_FLAG_LINE, VisibilityCondition,
};
use stunt_core::world::{UnbakedNode, UnbakedProps, placed_position};

/// The widest gap, in metres, between two planes that tie; wider ones are the depth buffer's.
/// A push of `2^-18` puts a loser this far in front behind the winner only beyond 65 m.
const GAP: f64 = 0.00025;
/// The least dot of two tied faces' unit normals. The cells the candidates share assume nearer
/// still, as two placements of one face give.
const PARALLEL: f64 = 0.99999;
/// The least area, in square metres, two tied faces overlap by.
const OVERLAP: f64 = 1e-3;
/// Placements whose centres lie within this of each other along the normal are level: neither
/// is on the visible side.
const LEVEL: f64 = 0.05;
/// The cell of the plane offsets the candidates are bucketed by, in metres.
const CELL: f64 = 0.25;

/// A placed shape: its id, position and ground height, by their bits.
type PlacementKey = (u16, [u32; 3], u32);

/// A level-of-detail switch and the branch of it a node stands behind.
type Gate = ([u32; 3], i32, i32, bool);

/// A triangle in the cell of one plane: the cell packed into one word ([`cell_key`]), and the
/// triangle's number.
type Entry = (u64, u32);

/// One un-baked node as the search sees it.
struct Node {
    id: NodeId,
    placement: usize,
    decal: bool,
}

/// One filled triangle of a node, where it is placed.
struct Triangle {
    node: usize,
    colour: u8,
    corners: [DVec3; 3],
    /// Its unit front normal, from the shape-space corners, so two placements of one face
    /// give the same bits.
    normal: DVec3,
    low: DVec3,
    high: DVec3,
}

impl Triangle {
    fn offset(&self) -> f64 {
        self.normal.dot(self.corners[0])
    }
}

/// How to settle the ties between the un-baked props.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Ties {
    /// One rank per [`UnbakedProps::nodes`] entry, or nothing when no faces tie: the node of
    /// rank 0 is drawn where it stands, and a higher rank is drawn farther from the eye.
    pub(crate) push_ranks: Vec<u8>,
    /// Each clear pair as `(winner, loser)` places in [`UnbakedProps::nodes`], in the order a
    /// single pass moving each winner-before-loser settles every chain.
    pub(crate) overtakes: Vec<(u32, u32)>,
}

/// The ties between the un-baked props.
///
/// Two faces tie when they belong to different placements, differ in colour, face the same way
/// and overlap in one plane, and are not behind opposite branches of one level-of-detail
/// switch. The face whose placement lies on the side it looks towards wins, as far-to-near
/// painting draws it.
pub(crate) fn ties(ir: &SodModelIr, unbaked: &UnbakedProps) -> Ties {
    let (nodes, triangles, centres) = collect(ir, unbaked);
    let mut clear = BTreeMap::new();
    let mut level = BTreeSet::new();
    let mut seen = HashSet::new();
    let mut bucket: Vec<(f64, u32, &Triangle)> = Vec::new();
    for cell in entries(&triangles).chunk_by(|a, b| a.0 == b.0) {
        bucket.clear();
        let faces = cell
            .iter()
            .filter_map(|&(_, i)| Some((i, triangles.get(i as usize)?)));
        // Scan along an axis the faces lie along, so the scan can stop early.
        let Some((_, first)) = faces.clone().next() else {
            continue;
        };
        if faces.clone().all(|(_, face)| face.colour == first.colour) {
            continue;
        }
        let normal = first.normal.abs();
        let axis = usize::from(normal.x >= normal.y && normal.x >= normal.z) * 2;
        bucket.extend(faces.map(|(i, face)| (face.low[axis], i, face)));
        bucket.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        for (at, &(_, i, a)) in bucket.iter().enumerate() {
            let end = a.high[axis];
            for &(start, j, b) in bucket.iter().skip(at + 1) {
                if start >= end {
                    break;
                }
                if a.colour == b.colour
                    || (a.low - GAP).cmpgt(b.high).any()
                    || (b.low - GAP).cmpgt(a.high).any()
                    || a.normal.dot(b.normal) < PARALLEL
                    || (b.corners[0] - a.corners[0]).dot(a.normal).abs() > GAP
                {
                    continue;
                }
                let (Some(na), Some(nb)) = (nodes.get(a.node), nodes.get(b.node)) else {
                    continue;
                };
                if na.placement == nb.placement
                    || na.decal
                    || nb.decal
                    || exclusive(&gates(ir, na.id), &gates(ir, nb.id))
                {
                    continue;
                }
                let area = overlap(a, b);
                // A pair can meet in two buckets.
                if area < OVERLAP || !seen.insert((i.min(j), i.max(j))) {
                    continue;
                }
                let (Some(&ca), Some(&cb)) = (centres.get(na.placement), centres.get(nb.placement))
                else {
                    continue;
                };
                let side = (ca - cb).dot(a.normal);
                if side.abs() < LEVEL {
                    level.insert((na.placement, nb.placement));
                    level.insert((nb.placement, na.placement));
                } else {
                    let pair = if side > 0.0 {
                        (a.node, b.node)
                    } else {
                        (b.node, a.node)
                    };
                    *clear.entry(pair).or_insert(0.0) += area;
                }
            }
        }
    }
    if clear.is_empty() && level.is_empty() {
        return Ties::default();
    }
    let placement_of: Vec<usize> = nodes.iter().map(|node| node.placement).collect();
    rank(&placement_of, &clear, &level)
}

/// The nodes, their filled triangles, and each placement's box centre; placements are numbered
/// in the order of their keys.
fn collect(ir: &SodModelIr, unbaked: &UnbakedProps) -> (Vec<Node>, Vec<Triangle>, Vec<DVec3>) {
    let key = |node: &UnbakedNode| -> PlacementKey {
        let shape = unbaked
            .meshes
            .get(node.mesh as usize)
            .map_or(0, |mesh| mesh.shape);
        (shape, node.pos.map(f32::to_bits), node.base_y.to_bits())
    };
    let mut keys: Vec<PlacementKey> = unbaked.nodes.iter().map(key).collect();
    keys.sort_unstable();
    keys.dedup();
    let mut boxes = vec![(DVec3::MAX, DVec3::MIN); keys.len()];
    let mut nodes = Vec::with_capacity(unbaked.nodes.len());
    let mut triangles = Vec::new();
    for (at, node) in unbaked.nodes.iter().enumerate() {
        let placement = keys.binary_search(&key(node)).unwrap_or_default();
        let decal = matches!(
            ir.nodes.get(node.node.0 as usize).map(|n| &n.kind),
            Some(NodeKind::Mesh { is_decal: true, .. })
        );
        nodes.push(Node {
            id: node.node,
            placement,
            decal,
        });
        let Some(mesh) = unbaked.meshes.get(node.mesh as usize) else {
            continue;
        };
        for corners in mesh.indices.as_chunks::<3>().0 {
            let [Some(a), Some(b), Some(c)] = corners.map(|i| mesh.vertices.get(i as usize)) else {
                continue;
            };
            let vertices = [a, b, c];
            let local = vertices.map(|v| DVec3::from(v.position.map(f64::from)));
            let placed = vertices.map(|v| {
                let p = placed_position(v.position, node.pos, node.base_y);
                DVec3::from(p.map(f64::from))
            });
            let low = placed[0].min(placed[1]).min(placed[2]);
            let high = placed[0].max(placed[1]).max(placed[2]);
            if let Some(bounds) = boxes.get_mut(placement) {
                *bounds = (bounds.0.min(low), bounds.1.max(high));
            }
            if vertices
                .iter()
                .any(|v| v.flags & (VERTEX_FLAG_LINE | VERTEX_FLAG_DISC) != 0)
            {
                continue;
            }
            // The front is the side a clockwise winding shows.
            let cross = (local[2] - local[0]).cross(local[1] - local[0]);
            if cross.length() < 1e-4 {
                continue;
            }
            triangles.push(Triangle {
                node: at,
                colour: a.palette_index,
                corners: placed,
                normal: cross.normalize(),
                low,
                high,
            });
        }
    }
    let centres = boxes
        .iter()
        .map(|&(low, high)| (low + high) * 0.5)
        .collect();
    (nodes, triangles, centres)
}

/// The level-of-detail branches `node` and its ancestors stand behind.
fn gates(ir: &SodModelIr, node: NodeId) -> Vec<Gate> {
    std::iter::successors(ir.nodes.get(node.0 as usize), |node| {
        ir.nodes.get(node.parent?.0 as usize)
    })
    .filter_map(|node| match node.visibility {
        VisibilityCondition::LodBranch {
            point,
            ext,
            splitdist,
            near,
        } => Some((point.map(f32::to_bits), ext, splitdist, near)),
        _ => None,
    })
    .collect()
}

/// Whether one switch keeps the two apart, so they never draw together.
fn exclusive(a: &[Gate], b: &[Gate]) -> bool {
    a.iter().any(|g| {
        b.iter()
            .any(|h| (g.0, g.1, g.2) == (h.0, h.1, h.2) && g.3 != h.3)
    })
}

/// The cell of a plane whose normal rounds to `normal` 64ths and whose offset lies in the
/// `cell`th [`CELL`].
#[expect(
    clippy::cast_sign_loss,
    reason = "the fields are offset to be non-negative before the cast"
)]
fn cell_key(normal: IVec3, cell: i64) -> u64 {
    let [x, y, z] = normal.to_array().map(|n| (n + 64) as u64);
    (x << 56) | (y << 48) | (z << 40) | ((cell + (1 << 39)) as u64 & ((1 << 40) - 1))
}

/// The triangles sorted by plane cell, then number. A plane within [`GAP`] above a cell's floor
/// goes into the cell below too.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a rounded unit normal times 64, a plane offset in cells and a triangle's number \
              are small integers"
)]
fn entries(triangles: &[Triangle]) -> Vec<Entry> {
    let mut entries = Vec::with_capacity(triangles.len());
    for (at, triangle) in triangles.iter().enumerate() {
        let normal: IVec3 = (triangle.normal * 64.0).round().as_ivec3();
        let cells = triangle.offset() / CELL;
        let cell = cells.floor();
        entries.push((cell_key(normal, cell as i64), at as u32));
        if (cells - cell) * CELL <= GAP {
            entries.push((cell_key(normal, cell as i64 - 1), at as u32));
        }
    }
    entries.sort_unstable();
    entries
}

/// The area `a` and `b` share, seen along `a`'s normal.
fn overlap(a: &Triangle, b: &Triangle) -> f64 {
    let origin = a.corners[0];
    let u = (a.corners[1] - origin).normalize();
    let v = a.normal.cross(u);
    let flat = |triangle: &Triangle| {
        let mut corners = triangle
            .corners
            .map(|p| DVec2::new((p - origin).dot(u), (p - origin).dot(v)));
        if (corners[1] - corners[0]).perp_dot(corners[2] - corners[0]) < 0.0 {
            corners.swap(1, 2);
        }
        corners
    };
    let clip = flat(b);
    let mut shared = flat(a).to_vec();
    for (&from, &to) in clip.iter().zip(clip.iter().cycle().skip(1)) {
        let inside = |p: DVec2| (to - from).perp_dot(p - from);
        let subject = std::mem::take(&mut shared);
        for (&p, &q) in subject.iter().zip(subject.iter().cycle().skip(1)) {
            let (at_p, at_q) = (inside(p), inside(q));
            if at_p >= 0.0 {
                shared.push(p);
            }
            if (at_p >= 0.0) != (at_q >= 0.0) {
                shared.push(p.lerp(q, at_p / (at_p - at_q)));
            }
        }
    }
    let doubled: f64 = shared
        .iter()
        .zip(shared.iter().cycle().skip(1))
        .map(|(p, q)| p.perp_dot(*q))
        .sum();
    doubled.abs() * 0.5
}

/// The rank of each node and the clear pairs that hold, given each node's placement (numbered from 0), the clear pairs as
/// `(winner, loser)` nodes with their summed overlap area, and the level pairs as placements,
/// each in both directions.
///
/// A clear winner ranks below its loser; a pair that would close a cycle is dropped, smallest
/// area first. Level placements take different ranks, every node of one moving together.
/// A rank past [`u8::MAX`] saturates, where ties return.
fn rank(
    placement_of: &[usize],
    clear: &BTreeMap<(usize, usize), f64>,
    level: &BTreeSet<(usize, usize)>,
) -> Ties {
    let mut pairs: Vec<((usize, usize), f64)> = clear.iter().map(|(&p, &a)| (p, a)).collect();
    pairs.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    let mut beaten: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for ((winner, loser), _) in pairs {
        if !reaches(&beaten, loser, winner) {
            beaten.entry(winner).or_default().push(loser);
        }
    }
    // Each node's order: the longest chain of winners above it.
    let mut order = vec![0usize; placement_of.len()];
    loop {
        let mut moved = false;
        for (&winner, losers) in &beaten {
            let below = order.get(winner).map_or(0, |&o| o + 1);
            for &loser in losers {
                if let Some(slot) = order.get_mut(loser)
                    && *slot < below
                {
                    *slot = below;
                    moved = true;
                }
            }
        }
        if !moved {
            break;
        }
    }
    let mut overtakes: Vec<(usize, usize)> = beaten
        .iter()
        .flat_map(|(&winner, losers)| losers.iter().map(move |&loser| (winner, loser)))
        .collect();
    overtakes.sort_by_key(|&(winner, loser)| (order.get(loser).copied(), winner, loser));
    let overtakes = overtakes
        .into_iter()
        .filter_map(|(winner, loser)| Some((winner.try_into().ok()?, loser.try_into().ok()?)))
        .collect();
    // Level placements take the lowest colour no neighbour has, in placement order.
    let mut colours: BTreeMap<usize, usize> = BTreeMap::new();
    for &(placement, _) in level {
        if colours.contains_key(&placement) {
            continue;
        }
        let taken: BTreeSet<usize> = level
            .range((placement, 0)..=(placement, usize::MAX))
            .filter_map(|(_, other)| colours.get(other).copied())
            .collect();
        let free = (0..=taken.len())
            .find(|colour| !taken.contains(colour))
            .unwrap_or_default();
        colours.insert(placement, free);
    }
    let count = colours.values().max().map_or(1, |&colour| colour + 1);
    let push_ranks = order
        .iter()
        .zip(placement_of)
        .map(|(&order, placement)| {
            let rank = order * count + colours.get(placement).copied().unwrap_or(0);
            u8::try_from(rank).unwrap_or(u8::MAX)
        })
        .collect();
    Ties {
        push_ranks,
        overtakes,
    }
}

/// Whether a chain of `beaten` leads from `from` to `to`.
fn reaches(beaten: &BTreeMap<usize, Vec<usize>>, from: usize, to: usize) -> bool {
    let mut seen = BTreeSet::new();
    let mut next = vec![from];
    while let Some(at) = next.pop() {
        if at == to {
            return true;
        }
        if seen.insert(at) {
            next.extend(beaten.get(&at).into_iter().flatten());
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use stunt_core::contracts::{SCENERY_PROP, SodVertex};
    use stunt_core::world::SharedMesh;

    use super::*;

    /// One face of a placed box: a 4 m by 3 m quad at `z` in the shape's space, `x` -2 to 2.
    #[derive(Clone, Copy)]
    struct Face {
        shape: u16,
        pos: [f32; 3],
        z: f32,
        colour: u8,
        /// The face looks towards +z, else -z.
        front: bool,
        decal: bool,
        /// The level-of-detail switch it stands behind, as `(ext, near)`.
        gate: Option<(i32, bool)>,
    }

    impl Face {
        fn new(pos: [f32; 3], z: f32, colour: u8, front: bool) -> Self {
            Self {
                shape: 1,
                pos,
                z,
                colour,
                front,
                decal: false,
                gate: None,
            }
        }
    }

    fn scene(faces: &[Face]) -> (SodModelIr, UnbakedProps) {
        let mut ir = SodModelIr::new("WORLD");
        let identity = glam::Mat4::IDENTITY.to_cols_array();
        let mut props = UnbakedProps::default();
        for (at, face) in (0u32..).zip(faces) {
            let parent = face.gate.map(|(ext, near)| {
                ir.allocate_node(
                    "WORLD_LOD",
                    None,
                    identity,
                    VisibilityCondition::LodBranch {
                        point: [0.0; 3],
                        ext,
                        splitdist: 100,
                        near,
                    },
                    NodeKind::TransformGroup,
                )
            });
            let node: NodeId = ir.allocate_node(
                "WORLD_GATED",
                parent,
                identity,
                VisibilityCondition::Always,
                NodeKind::Mesh {
                    vertex_offset: 0,
                    vertex_count: 0,
                    index_offset: 0,
                    index_count: 0,
                    is_decal: face.decal,
                },
            );
            let vertices = [[-2.0, 0.0], [2.0, 0.0], [2.0, 3.0], [-2.0, 3.0]]
                .map(|[x, y]| SodVertex {
                    position: [x, y, face.z],
                    normal: [0.0, 0.0, 1.0],
                    palette_index: face.colour,
                    flags: 4,
                    scenery_class: SCENERY_PROP,
                    decal_tie: 0,
                    list_rank: 0,
                    floor_bias: 0.0,
                    true_colour: [0; 4],
                    smooth_normal: [0; 4],
                })
                .to_vec();
            // Clockwise seen from the side the face looks towards.
            let indices = if face.front {
                vec![0, 2, 1, 0, 3, 2]
            } else {
                vec![0, 1, 2, 0, 2, 3]
            };
            props.meshes.push(SharedMesh {
                authored: false,
                shape: face.shape,
                vertices,
                indices,
                rank_sphere: None,
            });
            props.nodes.push(UnbakedNode {
                node,
                mesh: at,
                pos: face.pos,
                base_y: 0.0,
                rank_sphere_at: 0,
            });
        }
        (ir, props)
    }

    fn ranks(faces: &[Face]) -> Vec<u8> {
        let (ir, props) = scene(faces);
        ties(&ir, &props).push_ranks
    }

    /// Two 16 m deep boxes back to back at `z = 0`: A behind it, with its outside face on it,
    /// and B in front, with its inside face on it looking the same way.
    fn back_to_back() -> [Face; 4] {
        let a = [0.0, 0.0, -8.0];
        let b = [0.0, 0.0, 8.0];
        [
            Face::new(a, 8.0, 10, true),
            Face::new(a, -8.0, 11, false),
            Face::new(b, -8.0, 20, true),
            Face::new(b, 8.0, 21, false),
        ]
    }

    #[test]
    fn the_face_whose_object_is_out_of_sight_yields() {
        let faces = back_to_back();
        assert_eq!(ranks(&faces), [1, 0, 0, 0]);
        let [a, far_a, b, far_b] = faces;
        assert_eq!(ranks(&[b, far_b, a, far_a]), [0, 0, 1, 0]);
    }

    #[test]
    fn opposite_branches_of_one_switch_never_tie() {
        let mut faces = back_to_back();
        faces[0].gate = Some((1, true));
        faces[2].gate = Some((1, false));
        assert!(ranks(&faces).is_empty());
        faces[2].gate = Some((2, false));
        assert_eq!(ranks(&faces), [1, 0, 0, 0]);
    }

    #[test]
    fn faces_that_cannot_flicker_are_left_alone() {
        let mut same_colour = back_to_back();
        same_colour[2].colour = 10;
        let mut apart = back_to_back();
        apart[2].pos[2] += 0.001;
        apart[3].pos[2] += 0.001;
        let mut beside = back_to_back();
        beside[2].pos[0] = 4.0;
        beside[3].pos[0] = 4.0;
        let mut decal = back_to_back();
        decal[2].decal = true;
        for (case, faces) in [
            ("one colour", same_colour),
            ("1 mm apart", apart),
            ("edges touching", beside),
            ("a decal", decal),
        ] {
            assert!(ranks(&faces).is_empty(), "{case}");
        }
    }

    #[test]
    fn level_placements_move_whole_and_apart_from_their_neighbours() {
        let faces: Vec<Face> = (0u8..3)
            .flat_map(|at| {
                let pos = [f32::from(at) * 3.0, 0.0, 0.0];
                [
                    Face::new(pos, 0.0, 10 + at, true),
                    Face::new(pos, -4.0, 40, false),
                ]
            })
            .collect();
        let got = ranks(&faces);
        assert_eq!(got, [0, 0, 1, 1, 0, 0]);
    }

    #[test]
    fn a_world_is_always_ranked_the_same() {
        let faces = back_to_back();
        assert_eq!(ranks(&faces), ranks(&faces));
    }

    /// Ranks of nodes that are each a placement of their own, unless `placement_of` says.
    fn ordered(
        placement_of: &[usize],
        clear: &[((usize, usize), f64)],
        level: &[(usize, usize)],
    ) -> Vec<u8> {
        rank(
            placement_of,
            &clear.iter().copied().collect(),
            &level.iter().copied().collect(),
        )
        .push_ranks
    }

    #[test]
    fn a_clear_pair_is_listed_whatever_the_node_order() {
        let overtakes = |faces: &[Face]| {
            let (ir, props) = scene(faces);
            ties(&ir, &props).overtakes
        };
        let faces = back_to_back();
        assert_eq!(overtakes(&faces), [(2, 0)]);
        let [a, far_a, b, far_b] = faces;
        assert_eq!(overtakes(&[b, far_b, a, far_a]), [(0, 2)]);
    }

    #[test]
    fn a_level_pair_is_not_listed() {
        let got = rank(
            &[0, 1],
            &BTreeMap::new(),
            &[(0, 1), (1, 0)].into_iter().collect(),
        );
        assert_eq!(got.overtakes, []);
    }

    #[test]
    fn a_chain_is_listed_from_its_front() {
        // 2 beats 1 beats 0.
        let clear = [((1, 0), 1.0), ((2, 1), 1.0)].into_iter().collect();
        let got = rank(&[0, 1, 2], &clear, &BTreeSet::new());
        assert_eq!(got.overtakes, [(2, 1), (1, 0)]);
    }

    #[test]
    fn a_cycle_drops_its_smallest_pair() {
        let cycle = [((0, 1), 3.0), ((1, 2), 2.0), ((2, 0), 1.0)];
        assert_eq!(ordered(&[0, 1, 2], &cycle, &[]), [0, 1, 2]);
    }

    #[test]
    fn clear_winners_stay_in_front_and_level_placements_apart() {
        // 0 beats 1; placements of 1 and 2 are level.
        let got = ordered(&[0, 1, 2], &[((0, 1), 1.0)], &[(1, 2), (2, 1)]);
        assert!(got[0] < got[1], "{got:?}");
        assert_ne!(got[1], got[2], "{got:?}");
    }

    #[test]
    fn a_chain_past_the_last_rank_saturates() {
        let placements: Vec<usize> = (0..300).collect();
        let chain: Vec<_> = (0..299).map(|at| ((at, at + 1), 1.0)).collect();
        let got = ordered(&placements, &chain, &[]);
        assert_eq!((got[1], got[255], got[299]), (1, 255, 255));
    }
}
