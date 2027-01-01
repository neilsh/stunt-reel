//! The order `PLAYONE` paints whole actors in: its scenery walk hands the pending list from
//! node to node, and each place that draws a list sorts it with the entry sort
//! (`research/playone-exe/scene-walk-actors.md`).
//!
//! The walk here follows only the branches that still hold an actor, so it draws nothing
//! else. An actor with a collision bucket at a drawn leaf is painted between the entries behind
//! that leaf's object and those in front of it; its place among the object's own polygons is
//! not modelled.

use std::collections::{BTreeMap, HashMap};

use crate::contracts::{CameraTransform, SodModelIr};

use super::actor_cull::{ActorCull, FRUSTUM, QueuedActor, dos_fixed, long, word};
use super::probe::Buckets;
use super::scenery::{SceneryTree, ScnNode, scn_i16, scn_operands, scn_u16};
use super::slot_order::{plane_sum, slope_greater};

/// Node visits one walk may spend, past which a malformed tree draws the lists it holds.
const VISIT_BUDGET: u32 = 1 << 16;
/// Nesting one walk may reach, likewise.
const DEPTH_LIMIT: u32 = 512;

/// The words of a shape's header the walk culls an `SP_LEAF`'s object by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
struct LeafShape {
    bounding_size: u16,
    scale_index: u8,
    ground_y_offset: i16,
}

/// One actor in `PLAYONE`'s pending list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WalkEntry {
    /// The caller's number for the actor, which [`ActorWalk::paint_order`] returns.
    actor: u32,
    /// The high words of the slot's `x`, `y` and `z` in `DOS` axes.
    at: [i64; 3],
    /// How far either side of a plane the entry reaches.
    extent: i64,
    queued: QueuedActor,
    buckets: Buckets,
}

impl WalkEntry {
    /// The entry of actor `actor`, whose slot is at `position` (`[I1]` metres) and reaches
    /// `extent` metres either side ([`super::SlotEntry::extent_of`]), queued as `queued`.
    #[must_use]
    pub fn new(actor: u32, position: [f32; 3], extent: i32, queued: QueuedActor) -> Self {
        Self {
            actor,
            at: dos_fixed(position).map(|c| i64::from(c >> 16)),
            extent: i64::from(extent),
            queued,
            buckets: Buckets::default(),
        }
    }

    /// The entry with the collision buckets its slot's probe recorded.
    #[must_use]
    pub fn with_buckets(self, buckets: Buckets) -> Self {
        Self { buckets, ..self }
    }
}

/// The scenery tree as the actor walk reads it, with the headers of the shapes it places.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ActorWalk {
    words: Vec<i32>,
    link_bias: u32,
    shapes: BTreeMap<u16, LeafShape>,
}

/// Whether the entry sort draws `a` before `b`: `a`'s depth word is the larger at the
/// coarser of the two exponents (image `0x1BAB..0x1BC7`).
fn farther(a: QueuedActor, b: QueuedActor) -> bool {
    let shift = |depth: i16, by: i32| depth >> by.clamp(0, 15);
    let gap = i32::from(a.exponent).saturating_sub(i32::from(b.exponent));
    shift(a.depth, gap) > shift(b.depth, gap.saturating_neg())
}

/// Appends `list` to `out` as `0x1B8C` draws it: each entry after the first is inserted into
/// a binary tree rooted at the first, the farther to the right, a tie to the left, and the
/// tree is walked right, node, left.
fn draw_list(list: &[WalkEntry], out: &mut Vec<u32>) {
    let mut children: Vec<[Option<usize>; 2]> = vec![[None; 2]; list.len()];
    for (new, entry) in list.iter().enumerate().skip(1) {
        let mut at = 0;
        while let Some(node) = list.get(at) {
            let side = usize::from(farther(entry.queued, node.queued));
            let Some(child) = children.get_mut(at).and_then(|c| c.get_mut(side)) else {
                break;
            };
            if let Some(next) = *child {
                at = next;
            } else {
                *child = Some(new);
                break;
            }
        }
    }
    let mut stack = Vec::new();
    let mut next = (!list.is_empty()).then_some(0);
    loop {
        while let Some(at) = next {
            stack.push(at);
            next = children.get(at).and_then(|&[_, right]| right);
        }
        let Some(at) = stack.pop() else {
            return;
        };
        out.extend(list.get(at).map(|e| e.actor));
        next = children.get(at).and_then(|&[left, _]| left);
    }
}

/// Splits `list` as a plane or slope does: the entries `first` takes and the rest, each
/// pushed onto the head of its list, which reverses their order.
fn split(
    list: &[WalkEntry],
    first: impl Fn(&WalkEntry) -> bool,
) -> (Vec<WalkEntry>, Vec<WalkEntry>) {
    let (mut taken, mut rest): (Vec<_>, Vec<_>) = list.iter().partition(|&e| first(e));
    taken.reverse();
    rest.reverse();
    (taken, rest)
}

/// One frame's walk.
struct Walk<'a> {
    tree: &'a ActorWalk,
    cull: &'a ActorCull,
    /// The lens word `0x22A4`.
    lod: u16,
    /// The high words of the eye and of the negated eye.
    eye_hi: [i64; 3],
    eye_neg: [i64; 3],
    visits: u32,
    out: Vec<u32>,
}

impl Walk<'_> {
    /// The word index a link names; 0 for none.
    fn link(&self, word: i32) -> usize {
        if word == 0 {
            return 0;
        }
        (word.cast_unsigned().saturating_add(self.tree.link_bias) / 2) as usize
    }

    /// Walks the chain from node `ni` at the accumulated position `pos` with the pending
    /// `list`.
    fn walk(&mut self, mut ni: usize, mut pos: [i64; 3], list: &[WalkEntry], depth: u32) {
        if list.is_empty() {
            return;
        }
        // The depth word a near `SP_1NODE` hands the `SP_1NODE` it links to.
        let mut carried = None;
        loop {
            self.visits = self.visits.saturating_add(1);
            let op = self.tree.words.get(ni).copied();
            let (Some(op), true) = (
                op,
                ni != 0 && self.visits <= VISIT_BUDGET && depth <= DEPTH_LIMIT,
            ) else {
                return draw_list(list, &mut self.out);
            };
            let words = &self.tree.words;
            let reused = carried.take();
            let add = |pos: [i64; 3], by: [i64; 3]| {
                let mut sum = pos;
                for (s, b) in sum.iter_mut().zip(by) {
                    *s = s.saturating_add(b);
                }
                sum
            };
            match op {
                // SP_POS: x, y, z, next.
                0 => {
                    let Some([x, y, z, next]) = scn_operands(words, ni) else {
                        break;
                    };
                    pos = add(pos, [x, y, z].map(|w| i64::from(scn_i16(w))));
                    ni = self.link(next);
                }
                // SP_POSXZ: x, z, next.
                22 => {
                    let Some([x, z, next]) = scn_operands(words, ni) else {
                        break;
                    };
                    pos = add(pos, [i64::from(scn_i16(x)), 0, i64::from(scn_i16(z))]);
                    ni = self.link(next);
                }
                // SP_1NODE: obj, ext, splitdist, next. A near node walks `next`; a culled or
                // far one draws its stand-in, which holds no actor, and then the list.
                2 => {
                    let Some([_, ext, splitdist, next]) = scn_operands(words, ni) else {
                        break;
                    };
                    let ext = scn_u16(ext);
                    let Some(z) = reused.or_else(|| self.node_depth(pos, ext)) else {
                        break;
                    };
                    if self.far(z, ext, scn_i16(splitdist)) {
                        break;
                    }
                    carried = Some(z);
                    ni = self.link(next);
                }
                // SP_2NODE: the first child is walked with an empty list.
                4 => {
                    let Some([_, next]) = scn_operands(words, ni) else {
                        break;
                    };
                    ni = self.link(next);
                }
                // SP_XPLANE, SP_ZPLANE: ptr (greater side), next (lesser), sortvalue.
                6 | 8 => {
                    let Some([ptr, next, sortvalue]) = scn_operands(words, ni) else {
                        break;
                    };
                    let axis = if op == 6 { 0 } else { 2 };
                    let origin = pos.get(axis).copied().unwrap_or(0);
                    let origin = i32::try_from(origin).unwrap_or_default();
                    let sum =
                        plane_sum(self.eye_neg, axis, origin, scn_u16(sortvalue).cast_signed());
                    let at = |v: &[i64; 3]| v.get(axis).copied().unwrap_or(0);
                    let plane = i64::from(word(at(&self.eye_hi).wrapping_add(sum)));
                    let eye_greater = word(sum) < 0;
                    let (greater, lesser) = split(list, |e| {
                        let gap = i64::from(word(plane.wrapping_sub(at(&e.at))));
                        if gap > 0 && gap >= e.extent {
                            false
                        } else if gap <= 0 && gap.saturating_add(e.extent) <= 0 {
                            true
                        } else if e.buckets.single().is_some() {
                            // A cut entry with one bucket goes to its centre's side.
                            gap <= 0
                        } else {
                            eye_greater
                        }
                    });
                    return self.sides(
                        (self.link(ptr), &greater),
                        (self.link(next), &lesser),
                        eye_greater,
                        pos,
                        depth,
                    );
                }
                // SP_HSLOPE, SP_VSLOPE: ptr, next, slope, coord. Entries go by their centres.
                16 | 18 => {
                    let Some([ptr, next, slope, coord]) = scn_operands(words, ni) else {
                        break;
                    };
                    let (slope, coord) =
                        (scn_u16(slope).cast_signed(), scn_u16(coord).cast_signed());
                    let (key, other) = if op == 16 { (0, 2) } else { (2, 0) };
                    let (greater, lesser) =
                        split(list, |e| slope_greater(e.at, key, other, slope, coord));
                    let eye_greater = slope_greater(self.eye_hi, key, other, slope, coord);
                    return self.sides(
                        (self.link(ptr), &greater),
                        (self.link(next), &lesser),
                        eye_greater,
                        pos,
                        depth,
                    );
                }
                // SP_LEAF: obj. A drawn object splits the list by depth around itself.
                10 => {
                    let object =
                        scn_operands(words, ni).and_then(|[obj]| self.object(scn_u16(obj), pos));
                    let Some(object) = object else {
                        break;
                    };
                    // A bucketed entry is painted among the object's polygons, so between
                    // the entries behind the object and those in front of it.
                    let node = ScnNode(u32::try_from(ni).unwrap_or(u32::MAX));
                    let (mut bucketed, rest): (Vec<WalkEntry>, Vec<WalkEntry>) =
                        list.iter().partition(|e| e.buckets.contains(node));
                    let (before, after) = split(&rest, |e| farther(e.queued, object));
                    draw_list(&before, &mut self.out);
                    // The head is pushed in list order and sorted as any list (`0x1B7F`).
                    bucketed.reverse();
                    draw_list(&bucketed, &mut self.out);
                    return draw_list(&after, &mut self.out);
                }
                // SP_GROUND, SP_GLEAF, SP_LIST: the list is dropped.
                12 | 14 | 20 => return,
                _ => break,
            }
        }
        draw_list(list, &mut self.out);
    }

    /// Walks a plane's or slope's two children, the side away from the eye first.
    fn sides(
        &mut self,
        greater: (usize, &[WalkEntry]),
        lesser: (usize, &[WalkEntry]),
        eye_greater: bool,
        pos: [i64; 3],
        depth: u32,
    ) {
        let (first, second) = if eye_greater {
            (lesser, greater)
        } else {
            (greater, lesser)
        };
        for (node, list) in [first, second] {
            self.walk(node, pos, list, depth.saturating_add(1));
        }
    }

    /// The depth word of the `SP_1NODE` at `pos` with extent `ext`, or `None` when the node
    /// is culled (image `0x20A7..0x2120`).
    fn node_depth(&self, pos: [i64; 3], ext: u16) -> Option<i16> {
        let mut relative = self.eye_neg;
        for (r, p) in relative.iter_mut().zip(pos) {
            *r = i64::from(word(r.wrapping_add(p)));
        }
        let [x, y, z] = self.cull.rotate(relative);
        let limit = word(i64::from(ext).saturating_add(i64::from(z)));
        if limit < 0 {
            return None;
        }
        let outside = |offset: i16, limit: i16| {
            offset > limit || i32::from(offset).saturating_add(i32::from(limit)) < 0
        };
        if outside(x, limit) || outside(y, limit) {
            return None;
        }
        let shift = u32::from(self.cull.shift()).saturating_add(1);
        let near = word(i64::from(ext >> shift).saturating_add(i64::from(z).saturating_add(2)));
        if near < 0 {
            return None;
        }
        let margin = i64::from(ext).saturating_mul(i64::from(self.cull.mantissa())) >> 16;
        for (offset, factor) in [x, y].into_iter().zip(FRUSTUM) {
            let spread = i64::from(near)
                .saturating_mul(factor)
                .saturating_add(0x8000)
                >> 16;
            let limit = word(spread.saturating_add(margin));
            if outside(offset, limit) {
                return None;
            }
        }
        Some(z)
    }

    /// Whether an `SP_1NODE` at depth word `z` draws its stand-in (image `0x2121..0x2135`).
    fn far(&self, z: i16, ext: u16, splitdist: i32) -> bool {
        let half = i64::from(ext >> 1);
        let beyond = word(i64::from(splitdist).saturating_sub(half));
        let threshold = if beyond < 0 {
            word(i64::from(beyond).saturating_add(half))
        } else {
            let scaled =
                i64::from(beyond.cast_unsigned()).saturating_mul(i64::from(self.lod)) >> 16;
            word(scaled.saturating_add(half))
        };
        z > threshold
    }

    /// The queued words of an `SP_LEAF`'s object, or `None` when the leaf is empty, its shape
    /// is unknown or the object is culled (image `0x220B..0x226E`).
    fn object(&self, shape: u16, pos: [i64; 3]) -> Option<QueuedActor> {
        let header = self.tree.shapes.get(&shape).filter(|_| shape != 0)?;
        let [x, y, z] = pos;
        let lift = i64::from(header.ground_y_offset).saturating_neg();
        let lift = match 16u32.checked_sub(u32::from(header.scale_index)) {
            Some(up) => lift << up,
            None => lift >> u32::from(header.scale_index).saturating_sub(16).min(63),
        };
        // The walk's 32-bit sums wrap.
        let fixed = [x << 16, (y << 16).saturating_add(lift), z << 16].map(long);
        self.cull
            .queue_fixed(fixed, header.bounding_size, header.scale_index)
    }
}

impl ActorWalk {
    /// The walk over `tree`, with the headers of `shapes`.
    #[must_use]
    pub fn new(tree: SceneryTree<'_>, shapes: &HashMap<u16, SodModelIr>) -> Self {
        let (words, link_bias) = tree.words();
        let shapes = shapes
            .iter()
            .filter_map(|(&id, shape)| {
                let header = shape.decode()?.header;
                Some((
                    id,
                    LeafShape {
                        bounding_size: header.bounding_size,
                        scale_index: header.scale_index,
                        ground_y_offset: header.ground_y_offset,
                    },
                ))
            })
            .collect();
        Self {
            words,
            link_bias,
            shapes,
        }
    }

    /// The actors of `entries`, given in slot order, in the order `PLAYONE` paints them from
    /// `camera`, whose cull is `cull`; an actor the walk drops is left out. With no tree the
    /// actors are one list.
    #[must_use]
    pub fn paint_order(
        &self,
        camera: &CameraTransform,
        cull: &ActorCull,
        entries: &[WalkEntry],
    ) -> Vec<u32> {
        // The queue pushes each entry onto the head of the list, highest slot first.
        let list: Vec<WalkEntry> = entries.iter().rev().copied().collect();
        let mut walk = Walk {
            tree: self,
            cull,
            lod: camera.lod_lens_words().0,
            eye_hi: cull.eye().map(|c| i64::from(c >> 16)),
            eye_neg: cull.eye().map(|c| i64::from(c.wrapping_neg() >> 16)),
            visits: 0,
            out: Vec::with_capacity(list.len()),
        };
        // Word 0 pads the tree; word 1 is its root.
        walk.walk(usize::from(self.words.len() > 1), [0; 3], &list, 0);
        walk.out
    }
}

#[cfg(test)]
#[path = "actor_walk_tests.rs"]
mod tests;
