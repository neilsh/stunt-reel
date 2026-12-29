//! The order an actor's shape is painted in, in the parity and modern looks: its visible triangles by list
//! place, each polygon's outline after its fill, each `OP_SORT`'s branches in the order its
//! facing flag picks (`docs/adr/0066-actor-shapes-are-painted-in-list-order-in-the-parity-look.md`).
//!
//! The places, each place's triangles and the `SORT` nesting are fixed per shape, so they are
//! built once at upload ([`PaintOrder::of`]); only the order of a `SORT`'s two branches
//! changes between draws. A draw computes its flags ([`PaintOrder::flags`]) and splices the
//! visible places' triangles into the frame's index list ([`PaintOrder::append`]), with no
//! sort.

use std::ops::Range;

use glam::Vec3;
use stunt_core::contracts::{SodModelIr, SortBranches, VisibilityCondition, arena_index};

use crate::mesh::GpuMeshSlice;

/// A run of a draw's painted indices that is all decal or all base.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PaintRun {
    /// The run's indices in the frame's paint index list.
    pub(crate) indices: Range<u32>,
    /// Whether the run's triangles are a decal slice's.
    pub(crate) decal: bool,
}

/// What painting one shape in list order needs, built from its outlined decode.
#[derive(Debug, Clone)]
pub(crate) struct PaintOrder {
    /// The shape's indices, as uploaded.
    indices: Vec<u32>,
    /// Where place `p`'s triangles start in [`Self::tris`]; `n + 1` entries.
    tri_start: Vec<u32>,
    /// Triangle numbers bucketed by place, ascending within a place, so a polygon's outline
    /// follows its fill.
    tris: Vec<u32>,
    /// Each triangle's slice in [`Self::slices`], or `u32::MAX` for one in none.
    tri_slice: Vec<u32>,
    /// The shape's slices: each one's first index and whether it is a decal slice.
    slices: Vec<(u32, bool)>,
    /// 1 + the highest place any triangle has: polygons past the last triangle draw nothing,
    /// and a `SORT` reaching past it is ignored.
    n: u32,
    /// The decode's `SORT`s, which a flag is indexed by.
    sorts: Vec<SortBranches>,
    /// The `SORT`s that order anything, `end <= n && start < end`, by `(start, Reverse(end))`.
    cands: Vec<usize>,
    /// Each `SORT`'s gate, replaced when a posed decode keeps the layout ([`Self::set_gates`]).
    gates: Vec<VisibilityCondition>,
}

impl PaintOrder {
    /// The order of `ir`, an outlined shape whose mesh slices are `slices`; `None` when `ir`
    /// is not painted.
    pub(crate) fn of(ir: &SodModelIr, slices: &[GpuMeshSlice]) -> Option<Self> {
        let paint = ir.paint.as_ref()?;
        let n = paint
            .places
            .iter()
            .copied()
            .max()
            .map_or(0, |p| p.saturating_add(1));
        let mut counts = vec![0u32; n as usize + 1];
        for &p in &paint.places {
            if let Some(c) = counts.get_mut(p as usize + 1) {
                *c = c.saturating_add(1);
            }
        }
        let mut total = 0u32;
        for c in &mut counts {
            total = total.saturating_add(*c);
            *c = total;
        }
        let tri_start = counts.clone();
        let mut fill = counts;
        let mut tris = vec![0u32; paint.places.len()];
        for (t, &p) in (0u32..).zip(&paint.places) {
            if let Some(at) = fill.get_mut(p as usize) {
                if let Some(slot) = tris.get_mut(*at as usize) {
                    *slot = t;
                }
                *at = at.saturating_add(1);
            }
        }
        let mut slice_list: Vec<(u32, bool)> = slices
            .iter()
            .map(|s| (s.index_offset, s.is_decal))
            .collect();
        slice_list.sort_unstable();
        let triangles = ir.indices.len() / 3;
        let mut tri_slice = vec![u32::MAX; triangles];
        for (k, s) in (0u32..).zip(slices) {
            let at = slice_list
                .binary_search(&(s.index_offset, s.is_decal))
                .map_or(k, arena_index);
            let first = (s.index_offset / 3) as usize;
            let last = first.saturating_add((s.index_count / 3) as usize);
            for slot in tri_slice
                .get_mut(first..last.min(triangles))
                .unwrap_or_default()
            {
                *slot = at;
            }
        }
        let mut cands: Vec<usize> = (0..paint.sorts.len())
            .filter(|&i| {
                paint
                    .sorts
                    .get(i)
                    .is_some_and(|s| s.end <= n && s.start < s.end)
            })
            .collect();
        cands.sort_by_key(|&i| {
            paint
                .sorts
                .get(i)
                .map(|s| (s.start, std::cmp::Reverse(s.end)))
        });
        Some(Self {
            indices: ir.indices.clone(),
            tri_start,
            tris,
            tri_slice,
            slices: slice_list,
            n,
            sorts: paint.sorts.clone(),
            cands,
            gates: paint.sorts.iter().map(|s| s.gate).collect(),
        })
    }

    /// Replaces each `SORT`'s gate with `gates`', one per `SORT`; a list of another length is
    /// ignored, since it comes from another layout.
    pub(crate) fn set_gates(&mut self, gates: &[VisibilityCondition]) {
        if gates.len() == self.gates.len() {
            self.gates.copy_from_slice(gates);
        }
    }

    /// Each `SORT`'s flag for a draw whose eye is at `eye` in the model's space: the gate's
    /// register verdict in `verdicts` where it has one, else the face tested at the eye; true,
    /// the inline branch first, for a gate that is not a face.
    pub(crate) fn flags(&self, eye: Vec3, verdicts: &[bool]) -> Vec<bool> {
        self.gates
            .iter()
            .map(|gate| match *gate {
                VisibilityCondition::FacesEye {
                    point,
                    normal,
                    replay,
                } => replay
                    .and_then(|at| verdicts.get(usize::from(at)).copied())
                    .unwrap_or_else(|| {
                        Vec3::from_array(normal).dot(Vec3::from_array(point) - eye) < 0.0
                    }),
                _ => true,
            })
            .collect()
    }

    /// The places in painted order: `lo..hi`, each candidate `SORT` among `cands` that lies in
    /// it emitting its halves swapped where its flag is false.
    fn emit(&self, lo: u32, hi: u32, cands: &[usize], flags: &[bool], out: &mut Vec<u32>) {
        let mut i = lo;
        let mut k = 0;
        while let Some(&c) = cands.get(k) {
            let Some(&s) = self.sorts.get(c).filter(|s| s.start >= i && s.end <= hi) else {
                k = k.saturating_add(1);
                continue;
            };
            out.extend(i..s.start);
            let mut j = k.saturating_add(1);
            while cands
                .get(j)
                .and_then(|&d| self.sorts.get(d))
                .is_some_and(|d| d.start < s.end)
            {
                j = j.saturating_add(1);
            }
            let kids = cands.get(k.saturating_add(1)..j).unwrap_or_default();
            if flags.get(c).copied().unwrap_or(true) {
                self.emit(s.start, s.mid, kids, flags, out);
                self.emit(s.mid, s.end, kids, flags, out);
            } else {
                self.emit(s.mid, s.end, kids, flags, out);
                self.emit(s.start, s.mid, kids, flags, out);
            }
            i = s.end;
            k = j;
        }
        out.extend(i..hi);
    }

    /// Appends the triangles of `visible` (slices of this shape) to `out` in painted order
    /// under `flags` ([`Self::flags`]), and returns them as runs of one decal flag, as ranges
    /// of `out`.
    pub(crate) fn append(
        &self,
        visible: &[GpuMeshSlice],
        flags: &[bool],
        out: &mut Vec<u32>,
    ) -> Vec<PaintRun> {
        let mut shown = vec![false; self.slices.len()];
        for s in visible {
            if let Some(slot) = self
                .slices
                .binary_search(&(s.index_offset, s.is_decal))
                .ok()
                .and_then(|at| shown.get_mut(at))
            {
                *slot = true;
            }
        }
        let mut order = Vec::with_capacity(self.n as usize);
        self.emit(0, self.n, &self.cands, flags, &mut order);
        let mut runs: Vec<PaintRun> = Vec::new();
        for place in order {
            let p = place as usize;
            let (Some(&from), Some(&to)) = (self.tri_start.get(p), self.tri_start.get(p + 1))
            else {
                continue;
            };
            for &t in self
                .tris
                .get(from as usize..to as usize)
                .unwrap_or_default()
            {
                let Some(&slice) = self.tri_slice.get(t as usize) else {
                    continue;
                };
                let Some((true, &(_, decal))) = shown
                    .get(slice as usize)
                    .copied()
                    .zip(self.slices.get(slice as usize))
                else {
                    continue;
                };
                let at = t as usize * 3;
                let Some(tri) = at.checked_add(3).and_then(|end| self.indices.get(at..end)) else {
                    continue;
                };
                let start = arena_index(out.len());
                out.extend_from_slice(tri);
                let end = arena_index(out.len());
                match runs.last_mut() {
                    Some(run) if run.decal == decal && run.indices.end == start => {
                        run.indices.end = end;
                    }
                    _ => runs.push(PaintRun {
                        indices: start..end,
                        decal,
                    }),
                }
            }
        }
        runs
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use stunt_core::contracts::{ListPaint, NodeKind, SodVertex};

    /// A shape of `places.len()` triangles, one vertex triple each, whose slices are `slices`
    /// (`(first triangle, triangle count, decal)`), painted with `places` and `sorts`.
    fn shape(
        places: &[u32],
        sorts: &[(u32, u32, u32)],
        slices: &[(u32, u32, bool)],
    ) -> (SodModelIr, Vec<GpuMeshSlice>) {
        let mut ir = SodModelIr::new("PAINT");
        let count = arena_index(places.len());
        ir.vertices = vec![
            SodVertex {
                position: [0.0; 3],
                normal: [0.0; 3],
                palette_index: 0,
                flags: 0,
                scenery_class: 0,
                decal_tie: 0,
                list_rank: 0,
                floor_bias: 0.0,
                true_colour: [0; 4],
                smooth_normal: [0; 4],
            };
            places.len() * 3
        ];
        ir.indices = (0..count * 3).collect();
        for &(first, len, decal) in slices {
            ir.allocate_node(
                "MESH",
                None,
                [0.0; 16],
                VisibilityCondition::Always,
                NodeKind::Mesh {
                    vertex_offset: 0,
                    vertex_count: count * 3,
                    index_offset: first * 3,
                    index_count: len * 3,
                    is_decal: decal,
                },
            );
        }
        ir.paint = Some(ListPaint {
            places: places.to_vec(),
            sorts: sorts
                .iter()
                .map(|&(start, mid, end)| SortBranches {
                    start,
                    mid,
                    end,
                    gate: VisibilityCondition::Always,
                })
                .collect(),
        });
        let gpu = slices
            .iter()
            .map(|&(first, len, decal)| GpuMeshSlice {
                index_offset: first * 3,
                index_count: len * 3,
                is_decal: decal,
                edge_offset: 0,
                edge_count: 0,
            })
            .collect();
        (ir, gpu)
    }

    /// The triangle numbers `append` emits.
    fn triangles(order: &PaintOrder, visible: &[GpuMeshSlice], flags: &[bool]) -> Vec<u32> {
        let mut out = Vec::new();
        order.append(visible, flags, &mut out);
        out.chunks(3).map(|t| t[0] / 3).collect()
    }

    #[test]
    fn no_sorts_paints_in_place_order_outline_after_fill() {
        // Fills of places 1 and 0, then their outlines.
        let (ir, slices) = shape(&[1, 0, 1, 0], &[], &[(0, 4, false)]);
        let order = PaintOrder::of(&ir, &slices).expect("painted");
        assert_eq!(triangles(&order, &slices, &[]), [1, 3, 0, 2]);
    }

    #[test]
    fn a_sort_whose_flag_is_false_swaps_its_branches() {
        let (ir, slices) = shape(&[0, 1, 2, 3], &[(1, 2, 3)], &[(0, 4, false)]);
        let order = PaintOrder::of(&ir, &slices).expect("painted");
        assert_eq!(triangles(&order, &slices, &[true]), [0, 1, 2, 3]);
        assert_eq!(triangles(&order, &slices, &[false]), [0, 2, 1, 3]);
    }

    #[test]
    fn a_nested_sort_in_a_second_branch_swaps_on_its_own() {
        // Outer 0..1..4, inner 1..2..3 lying in the outer's second branch.
        let (ir, slices) = shape(&[0, 1, 2, 3, 4], &[(0, 1, 4), (1, 2, 3)], &[(0, 5, false)]);
        let order = PaintOrder::of(&ir, &slices).expect("painted");
        assert_eq!(triangles(&order, &slices, &[true, false]), [0, 2, 1, 3, 4]);
        assert_eq!(triangles(&order, &slices, &[false, true]), [1, 2, 3, 0, 4]);
        assert_eq!(triangles(&order, &slices, &[false, false]), [2, 1, 3, 0, 4]);
    }

    #[test]
    fn a_sort_past_the_last_place_is_ignored() {
        let (ir, slices) = shape(&[0, 1, 2], &[(1, 2, 9)], &[(0, 3, false)]);
        let order = PaintOrder::of(&ir, &slices).expect("painted");
        assert_eq!(triangles(&order, &slices, &[false]), [0, 1, 2]);
    }

    #[test]
    fn hidden_slices_are_skipped_and_runs_split_at_decals() {
        let (ir, slices) = shape(
            &[0, 1, 2, 3, 4],
            &[],
            &[(0, 2, false), (2, 1, false), (3, 2, true)],
        );
        let order = PaintOrder::of(&ir, &slices).expect("painted");
        let visible = [slices[0], slices[2]];
        let mut out = vec![99];
        let runs = order.append(&visible, &[], &mut out);
        assert_eq!(
            out[1..].chunks(3).map(|t| t[0] / 3).collect::<Vec<_>>(),
            [0, 1, 3, 4]
        );
        assert_eq!(
            runs,
            [
                PaintRun {
                    indices: 1..7,
                    decal: false
                },
                PaintRun {
                    indices: 7..13,
                    decal: true
                },
            ]
        );
    }

    #[test]
    fn set_gates_replaces_gates_of_the_same_count_only() {
        let (ir, slices) = shape(&[0, 1], &[(0, 1, 2)], &[(0, 2, false)]);
        let mut order = PaintOrder::of(&ir, &slices).expect("painted");
        let face = VisibilityCondition::FacesEye {
            point: [0.0; 3],
            normal: [0.0, 0.0, 1.0],
            replay: None,
        };
        order.set_gates(&[face, face]);
        assert_eq!(order.flags(Vec3::new(0.0, 0.0, 5.0), &[]), [true]);
        order.set_gates(&[face]);
        // The eye in front of the face: normal · (point − eye) < 0.
        assert_eq!(order.flags(Vec3::new(0.0, 0.0, 5.0), &[]), [true]);
        assert_eq!(order.flags(Vec3::new(0.0, 0.0, -5.0), &[]), [false]);
        let replayed = VisibilityCondition::FacesEye {
            point: [0.0; 3],
            normal: [0.0, 0.0, 1.0],
            replay: Some(1),
        };
        order.set_gates(&[replayed]);
        assert_eq!(
            order.flags(Vec3::new(0.0, 0.0, 5.0), &[true, false]),
            [false]
        );
    }

    /// The #1736 prototype's order (`DbgPaint::places` and `emit`, then
    /// `GpuModel::dbg_paint_order`'s sort), with each triangle's rank `place + 1`.
    fn reference_order(
        places_of: &[u32],
        sorts: &[SortBranches],
        indices: &[u32],
        slices: &[GpuMeshSlice],
        flags: &[bool],
    ) -> (Vec<u32>, Vec<(u32, bool)>) {
        fn emit(
            sorts: &[SortBranches],
            lo: u32,
            hi: u32,
            cands: &[usize],
            flags: &[bool],
            out: &mut Vec<u32>,
        ) {
            let mut i = lo;
            let mut k = 0;
            while let Some(&c) = cands.get(k) {
                let s = sorts[c];
                if s.start < i || s.end > hi {
                    k += 1;
                    continue;
                }
                out.extend(i..s.start);
                let mut j = k + 1;
                while cands.get(j).is_some_and(|&d| sorts[d].start < s.end) {
                    j += 1;
                }
                let kids = &cands[k + 1..j];
                if flags.get(c).copied().unwrap_or(true) {
                    emit(sorts, s.start, s.mid, kids, flags, out);
                    emit(sorts, s.mid, s.end, kids, flags, out);
                } else {
                    emit(sorts, s.mid, s.end, kids, flags, out);
                    emit(sorts, s.start, s.mid, kids, flags, out);
                }
                i = s.end;
                k = j;
            }
            out.extend(i..hi);
        }
        let tri_rank: Vec<u32> = places_of.iter().map(|p| p + 1).collect();
        let n = tri_rank.iter().copied().max().unwrap_or(0);
        let mut cands: Vec<usize> = (0..sorts.len())
            .filter(|&i| sorts[i].end <= n && sorts[i].start < sorts[i].end)
            .collect();
        cands.sort_by_key(|&i| (sorts[i].start, std::cmp::Reverse(sorts[i].end)));
        let mut order = Vec::new();
        emit(sorts, 0, n, &cands, flags, &mut order);
        let mut places = vec![0u32; n as usize];
        for (place, &poly) in (0u32..).zip(&order) {
            if let Some(slot) = places.get_mut(poly as usize) {
                *slot = place;
            }
        }
        let mut tris: Vec<(u32, u32, bool)> = Vec::new();
        for slice in slices {
            let first = slice.index_offset / 3;
            for t in first..first + slice.index_count / 3 {
                let rank = tri_rank.get(t as usize).copied().unwrap_or(0);
                let key = if rank == 0 {
                    0
                } else {
                    places.get(rank as usize - 1).map_or(rank, |p| p + 1)
                };
                tris.push((key, t, slice.is_decal));
            }
        }
        tris.sort_unstable();
        let mut runs: Vec<(u32, bool)> = Vec::new();
        for &(_, _, decal) in &tris {
            match runs.last_mut() {
                Some((count, d)) if *d == decal => *count += 3,
                _ => runs.push((3, decal)),
            }
        }
        let out = tris
            .iter()
            .flat_map(|&(_, t, _)| indices[t as usize * 3..t as usize * 3 + 3].iter().copied())
            .collect();
        (out, runs)
    }

    /// The splice gives the prototype's indices and runs for shapes with nested `SORT`s,
    /// decal slices, multi-triangle places and outlines, under every flag combination and
    /// several visible-slice subsets.
    #[test]
    fn the_splice_equals_the_prototypes_sort() {
        let mut seed = 0x2545_f491u32;
        let mut next = |m: u32| {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed % m
        };
        for _ in 0..200 {
            let polygons = 3 + next(8);
            // Each polygon's fill triangles, then (base) every outline after all fills.
            let mut places = Vec::new();
            for p in 0..polygons {
                places.extend(std::iter::repeat_n(p, 1 + next(3) as usize));
            }
            for p in 0..polygons {
                if next(2) == 0 {
                    places.extend(std::iter::repeat_n(p, 4));
                }
            }
            let total = arena_index(places.len());
            // Nested SORTs inside 0..polygons, plus one out of range.
            let mut sorts = Vec::new();
            let mut spans = vec![(0, polygons)];
            for _ in 0..=next(4) {
                let (lo, hi) = spans[next(arena_index(spans.len())) as usize];
                if hi <= lo + 1 {
                    continue;
                }
                let start = lo + next(hi - lo);
                let end = start + 1 + next(hi - start);
                let mid = start + next(end - start + 1);
                sorts.push(SortBranches {
                    start,
                    mid,
                    end,
                    gate: VisibilityCondition::Always,
                });
                spans.push((start, mid));
                spans.push((mid, end));
            }
            sorts.push(SortBranches {
                start: 0,
                mid: 1,
                end: polygons + 3,
                gate: VisibilityCondition::Always,
            });
            // Slices: cut the triangles into 1..4 runs, some of them decals.
            let mut cuts = vec![0, total];
            for _ in 0..next(3) {
                cuts.push(next(total));
            }
            cuts.sort_unstable();
            cuts.dedup();
            let slices: Vec<(u32, u32, bool)> = cuts
                .windows(2)
                .map(|w| {
                    let &[a, b] = w else {
                        unreachable!("windows of two")
                    };
                    (a, b - a, next(2) == 0)
                })
                .collect();
            let raw: Vec<(u32, u32, u32)> = sorts.iter().map(|s| (s.start, s.mid, s.end)).collect();
            let (ir, gpu) = shape(&places, &raw, &slices);
            let order = PaintOrder::of(&ir, &gpu).expect("painted");
            for mask in 0..1u32 << sorts.len() {
                let flags: Vec<bool> = (0..sorts.len()).map(|k| (mask >> k) & 1 == 1).collect();
                for subset in 0..1u32 << gpu.len() {
                    let visible: Vec<GpuMeshSlice> = (0..gpu.len())
                        .filter(|k| (subset >> k) & 1 == 1)
                        .map(|k| gpu[k])
                        .collect();
                    let mut out = Vec::new();
                    let runs = order.append(&visible, &flags, &mut out);
                    let (want, want_runs) =
                        reference_order(&places, &sorts, &ir.indices, &visible, &flags);
                    assert_eq!(out, want);
                    let got: Vec<(u32, bool)> = runs
                        .iter()
                        .map(|r| (r.indices.end - r.indices.start, r.decal))
                        .collect();
                    assert_eq!(got, want_runs);
                }
            }
        }
    }
}
