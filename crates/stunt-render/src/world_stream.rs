//! The per-frame stream of the world's visible slices.
//!
//! [`WorldStream::restage`] stages, on the CPU, every slice of the lists it is given from a
//! [`WorldSource`], each slice's vertex window, indices, outline indices and apexes back to back,
//! and rewrites each slice in place to address the stream. An un-baked prop's slice is staged
//! from its shared mesh, placed as the bake would have placed it. Each streamed vertex's apex
//! is a 24 B [`ApexVertex`], its prop shape word included, so the stream needs no runs table.
//! The scene renderer draws the world from the stream ([`crate::stream_buffers`]): no buffer
//! holds the whole world.

use std::collections::HashMap;

use stunt_core::contracts::{
    RankSphere, SodVertex, VERTEX_FLAG_DISC, VERTEX_FLAG_LINE, arena_index,
};
use stunt_core::world::{PropRun, TerrainRun, UnbakedNode, UnbakedProps, placed_position};

use crate::mesh::{ApexVertex, GpuMeshSlice, UnbakedSlices, apex_vertices, mark_terrain, shaped};
use crate::outline::{Apex, own_apex, own_apexes_of};

/// What a stream copies from: the world's mesh and its outline list, and the props kept out
/// of that mesh with their shared meshes' outlines.
#[derive(Debug, Clone, Copy)]
pub(crate) struct WorldSource<'a> {
    /// The model's vertices.
    pub vertices: &'a [SodVertex],
    /// Each vertex's apex, in `vertices`' order; `None` when each is its own
    /// ([`own_apexes_of`] over `rank_spheres`), as the world's are, which saves the copy.
    pub apex: Option<&'a [Apex]>,
    /// The model's rank spheres, ascending and disjoint, that give list-ranked vertices their
    /// apex when `apex` is `None`.
    pub rank_spheres: &'a [RankSphere],
    /// The model's index arena, into `vertices`.
    pub indices: &'a [u32],
    /// The model's outline indices, into `vertices` ([`GpuModel::plan_outlined`](crate::mesh::GpuModel::plan_outlined)).
    pub edges: &'a [u32],
    /// The model's prop runs, in vertex order: each streamed vertex takes the shape word of the
    /// run that holds its source vertex.
    pub prop_runs: &'a [PropRun],
    /// The model's terrain patches, in vertex order: each streamed vertex of one takes its
    /// terrain word ([`crate::mesh::terrain_word`]).
    pub terrain: &'a [TerrainRun],
    /// The props kept out of `vertices`, drawn from their shared meshes.
    pub unbaked: &'a UnbakedProps,
    /// Their slices and outlines, as the plan numbered them past `indices` and `edges`.
    pub unbaked_slices: &'a UnbakedSlices,
}

/// What a [`WorldSource`] borrows, owned, for a renderer that streams the world after the scene
/// has released its mesh. The apex is each vertex's own ([`own_apexes_of`]), so none is copied.
#[derive(Debug, Default)]
pub(crate) struct StreamSource {
    /// The model's vertices.
    pub vertices: Vec<SodVertex>,
    /// The model's index arena, into `vertices`.
    pub indices: Vec<u32>,
    /// The model's outline indices, into `vertices`.
    pub edges: Vec<u32>,
    /// The model's prop runs, in vertex order.
    pub prop_runs: Vec<PropRun>,
    /// The model's terrain patches, in vertex order.
    pub terrain: Vec<TerrainRun>,
    /// The model's rank spheres, ascending by first vertex.
    pub rank_spheres: Vec<RankSphere>,
    /// The props kept out of `vertices`.
    pub unbaked: UnbakedProps,
    /// Their slices and their shared meshes' outlines.
    pub unbaked_slices: UnbakedSlices,
}

impl StreamSource {
    /// A source of `vertices`, `indices`, `edges`, `prop_runs` and `rank_spheres`, the last
    /// put in ascending order.
    pub(crate) fn new(
        vertices: Vec<SodVertex>,
        indices: Vec<u32>,
        edges: Vec<u32>,
        prop_runs: Vec<PropRun>,
        mut rank_spheres: Vec<RankSphere>,
    ) -> Self {
        rank_spheres.sort_by_key(|sphere| sphere.vertices.start);
        Self {
            vertices,
            indices,
            edges,
            prop_runs,
            rank_spheres,
            terrain: Vec::new(),
            unbaked: UnbakedProps::default(),
            unbaked_slices: UnbakedSlices::default(),
        }
    }

    /// The borrowed form [`WorldStream::restage`] reads.
    pub(crate) fn source(&self) -> WorldSource<'_> {
        WorldSource {
            vertices: &self.vertices,
            apex: None,
            rank_spheres: &self.rank_spheres,
            indices: &self.indices,
            edges: &self.edges,
            prop_runs: &self.prop_runs,
            terrain: &self.terrain,
            unbaked: &self.unbaked,
            unbaked_slices: &self.unbaked_slices,
        }
    }
}

impl WorldSource<'_> {
    /// The un-baked node `slice` is the whole slice of, if it is one.
    pub(crate) fn unbaked_node(&self, slice: GpuMeshSlice) -> Option<&UnbakedNode> {
        let slices = &self.unbaked_slices.slices;
        let at = slices
            .binary_search_by_key(&slice.index_offset, |(planned, _)| planned.index_offset)
            .ok()?;
        let &(planned, node) = slices.get(at)?;
        (planned == slice)
            .then(|| self.unbaked.nodes.get(node as usize))
            .flatten()
    }

    /// The part `start..end` of `whole`'s index run, with its share of `whole`'s outline;
    /// `None` when the run leaves `whole`, `whole` is an un-baked node's, or an edge of the run
    /// the cut finds leaves the piece's vertex window.
    ///
    /// The cut assumes the bake's fresh-vertex invariant
    /// ([`MeshSpans`](stunt_core::world::MeshSpans)): each placement's triangles are appended
    /// on fresh vertices, in index order, so a piece's edges are the run of `whole`'s outline
    /// whose two ends lie in the piece's own vertex window. The pieces' windows are ordered, so
    /// two binary searches find the run and a check of each edge rejects a shared edge the run
    /// holds.
    #[must_use]
    pub(crate) fn cut(&self, whole: GpuMeshSlice, start: u32, end: u32) -> Option<GpuMeshSlice> {
        let whole_end = whole.index_offset.checked_add(whole.index_count)?;
        if start < whole.index_offset || end > whole_end || start > end {
            return None;
        }
        if self.unbaked_node(whole).is_some() {
            return None;
        }
        let outline = self.edges.get(
            whole.edge_offset as usize..whole.edge_offset.checked_add(whole.edge_count)? as usize,
        )?;
        let pairs = outline.as_chunks::<2>().0;
        let rest = self.indices.get(start as usize..end as usize)?;
        let (Some(&first), Some(&last)) = (rest.iter().min(), rest.iter().max()) else {
            // An empty piece has no edges, at the point its next triangle would begin; one at
            // `whole`'s end reads no index of the next node.
            let next = self
                .indices
                .get(start as usize..whole_end as usize)
                .and_then(|rest| rest.iter().take(3).min().copied());
            let before = next.map_or(pairs.len(), |next| {
                pairs.partition_point(|&[p, q]| p.max(q) < next)
            });
            return Some(GpuMeshSlice {
                index_offset: start,
                index_count: 0,
                edge_offset: whole
                    .edge_offset
                    .checked_add(u32::try_from(before).ok()?.checked_mul(2)?)?,
                edge_count: 0,
                ..whole
            });
        };
        let after = last.checked_add(1)?;
        let from = pairs.partition_point(|&[p, q]| p.max(q) < first);
        let to = pairs.partition_point(|&[p, q]| p.min(q) < after);
        let run = pairs.get(from..to)?;
        if run
            .iter()
            .any(|&[p, q]| !(first..after).contains(&p) || !(first..after).contains(&q))
        {
            return None;
        }
        Some(GpuMeshSlice {
            index_offset: start,
            index_count: end.checked_sub(start)?,
            edge_offset: whole
                .edge_offset
                .checked_add(u32::try_from(from).ok()?.checked_mul(2)?)?,
            edge_count: u32::try_from(run.len()).ok()?.checked_mul(2)?,
            ..whole
        })
    }
}

/// A slice that does not belong to the [`WorldSource`] it was streamed from: its indices,
/// outline or vertex window leave the source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SliceOutsideSource;

/// The staged data of one frame's world slices, in stream order.
///
/// Each list's slices address the stream, not the source: offsets into [`Self::indices`] and
/// [`Self::edges`].
#[derive(Debug, Default)]
pub(crate) struct WorldStream {
    /// The copied vertex windows, back to back.
    pub vertices: Vec<SodVertex>,
    /// The windows' apexes and prop shape words, one per streamed vertex.
    pub apex: Vec<ApexVertex>,
    /// The slices' indices, rebased to the streamed vertices.
    pub indices: Vec<u32>,
    /// The slices' outline indices, rebased to the streamed vertices.
    pub edges: Vec<u32>,
    /// The streamed slices of the frame being restaged, before they replace the lists'.
    pub scratch: Vec<GpuMeshSlice>,
    /// Where each streamed slice ends, in stream order: a slice's triangles and outline name
    /// only the vertices between the previous end and its own.
    pub ends: Vec<StreamEnd>,
}

/// The lengths of a [`WorldStream`]'s vertex, index and outline lists after one slice.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct StreamEnd {
    /// [`WorldStream::vertices`]' length, which is also [`WorldStream::apex`]'s.
    pub vertices: u32,
    /// [`WorldStream::indices`]' length.
    pub indices: u32,
    /// [`WorldStream::edges`]' length.
    pub edges: u32,
}

impl WorldStream {
    /// Restages the stream from every slice of every list in `lists`, in the order given,
    /// replacing the last frame's and keeping its allocations, and replaces each slice with the
    /// one that addresses the stream.
    ///
    /// Each slice of the list `lists[i]` is clipped at `clips[i]`'s plane when that is `Some`
    /// ([`EyeClip`]); a list past the end of `clips` is not clipped.
    ///
    /// On an error the stream is left empty and the lists as they were.
    ///
    /// # Errors
    ///
    /// [`SliceOutsideSource`] when a slice does not belong to `source`.
    pub(crate) fn restage(
        &mut self,
        source: &WorldSource<'_>,
        lists: &mut [&mut Vec<GpuMeshSlice>],
        clips: &[Option<EyeClip>],
    ) -> Result<(), SliceOutsideSource> {
        self.clear();
        let mut streamed = std::mem::take(&mut self.scratch);
        streamed.clear();
        let staged = lists.iter().enumerate().try_for_each(|(at, list)| {
            let clip = clips.get(at).copied().flatten();
            list.iter().try_for_each(|&slice| {
                let mut slice = self.append(source, slice)?;
                if let Some(clip) = clip {
                    slice = self.clip_last(slice, &clip);
                }
                self.ends.push(StreamEnd {
                    vertices: arena_index(self.vertices.len()),
                    indices: arena_index(self.indices.len()),
                    edges: arena_index(self.edges.len()),
                });
                streamed.push(slice);
                Ok(())
            })
        });
        if staged.is_ok() {
            let mut next = streamed.iter().copied();
            for list in lists.iter_mut() {
                for slice in list.iter_mut() {
                    *slice = next.next().ok_or(SliceOutsideSource)?;
                }
            }
        } else {
            self.clear();
        }
        self.scratch = streamed;
        staged
    }

    /// Clips `slice`, the slice just appended, at `clip`'s planes, as `PLAYONE` clips a polygon
    /// in view coordinates before it projects and truncates the result
    /// (`research/playone-exe/sod-vm-spans.md#the-clip-volume-has-no-near-plane`, and
    /// `research/playone-exe/sod-vm-spans.md#projected-points-are-truncated-toward-the-centre`): a
    /// flat-coloured triangle [`EyeClip::cuts`] with a corner outside a plane is cut to the polygon
    /// inside them all, fanned from its first corner, and one wholly outside is dropped; an outline
    /// edge is cut or dropped the same way. A crossing is a vertex appended to the stream, on the
    /// segment between its two ends, a copy of the end inside the plane but for its position, and
    /// shared by every triangle and edge that cuts that segment at that plane. Every other triangle
    /// and edge streams as it was. Returns the slice as it now addresses the stream.
    fn clip_last(&mut self, slice: GpuMeshSlice, clip: &EyeClip) -> GpuMeshSlice {
        let triangles = self.indices.split_off(slice.index_offset as usize);
        let edges = self.edges.split_off(slice.edge_offset as usize);
        let mut crossings = HashMap::new();
        for &[a, b, c] in triangles.as_chunks::<3>().0 {
            let corners = [a, b, c].map(|at| self.vertices.get(at as usize));
            let [Some(va), Some(vb), Some(vc)] = corners else {
                self.indices.extend([a, b, c]);
                continue;
            };
            if !EyeClip::cuts(va)
                || !EyeClip::cuts(vb)
                || !EyeClip::cuts(vc)
                || va.palette_index != vb.palette_index
                || va.palette_index != vc.palette_index
                || [va, vb, vc].iter().all(|v| clip.inside(v.position))
            {
                self.indices.extend([a, b, c]);
                continue;
            }
            // Sutherland-Hodgman against each plane in turn: each corner inside, then each
            // crossing, in winding order, so the fan from the first keeps the winding.
            let mut polygon = vec![a, b, c];
            for plane in 0..PLANES {
                let mut next = Vec::with_capacity(polygon.len().saturating_add(1));
                for (at, &p) in polygon.iter().enumerate() {
                    // at < polygon.len(), so at + 1 is at most the length.
                    let q = polygon
                        .get(at + 1)
                        .or_else(|| polygon.first())
                        .copied()
                        .unwrap_or(p);
                    let (dp, dq) = (self.side(clip, plane, p), self.side(clip, plane, q));
                    if dp >= 0.0 {
                        next.push(p);
                    }
                    if (dp >= 0.0) != (dq >= 0.0) {
                        next.push(self.crossing(&mut crossings, plane, (p, dp), (q, dq)));
                    }
                }
                polygon = next;
            }
            if let [first, rest @ ..] = polygon.as_slice() {
                for pair in rest.windows(2) {
                    if let &[b, c] = pair {
                        self.indices.extend([*first, b, c]);
                    }
                }
            }
        }
        for &[p, q] in edges.as_chunks::<2>().0 {
            let ends = [p, q].map(|at| self.vertices.get(at as usize));
            let [Some(vp), Some(vq)] = ends else {
                self.edges.extend([p, q]);
                continue;
            };
            if !EyeClip::cuts(vp)
                || !EyeClip::cuts(vq)
                || (clip.inside(vp.position) && clip.inside(vq.position))
            {
                self.edges.extend([p, q]);
                continue;
            }
            let mut segment = Some((p, q));
            for plane in 0..PLANES {
                let Some((p, q)) = segment else { break };
                let (dp, dq) = (self.side(clip, plane, p), self.side(clip, plane, q));
                segment = match (dp >= 0.0, dq >= 0.0) {
                    (true, true) => Some((p, q)),
                    (false, false) => None,
                    (true, false) => {
                        Some((p, self.crossing(&mut crossings, plane, (p, dp), (q, dq))))
                    }
                    (false, true) => {
                        let start = self.crossing(&mut crossings, plane, (p, dp), (q, dq));
                        // The crossing copies `q`'s apex, but a line's first end names its
                        // terrain edge (`mark_terrain`), so the new first end keeps `p`'s.
                        let terrain = self.apex.get(p as usize).map(|a| a.terrain);
                        if let (Some(terrain), Some(at)) =
                            (terrain, self.apex.get_mut(start as usize))
                        {
                            at.terrain = terrain;
                        }
                        Some((start, q))
                    }
                };
            }
            if let Some((p, q)) = segment {
                self.edges.extend([p, q]);
            }
        }
        GpuMeshSlice {
            index_count: arena_index(self.indices.len()).saturating_sub(slice.index_offset),
            edge_count: arena_index(self.edges.len()).saturating_sub(slice.edge_offset),
            ..slice
        }
    }

    /// Which side of `clip`'s plane `plane` ([`EyeClip::sides`]) the stream's vertex `at` lies
    /// on: inside at 0 or above.
    fn side(&self, clip: &EyeClip, plane: usize, at: u32) -> f64 {
        self.vertices
            .get(at as usize)
            .and_then(|v| clip.sides(v.position).get(plane).copied())
            .unwrap_or(0.0)
    }

    /// The stream's vertex where the segment between `a` and `b` (each a streamed vertex and
    /// its [`EyeClip::sides`] value for `plane`), one on each side of that plane, crosses it;
    /// appended the first time that segment is asked for, from either end.
    fn crossing(
        &mut self,
        crossings: &mut HashMap<(u32, u32, usize), u32>,
        plane: usize,
        a: (u32, f64),
        b: (u32, f64),
    ) -> u32 {
        let ((inside, d_in), (outside, d_out)) = if a.1 >= 0.0 { (a, b) } else { (b, a) };
        if let Some(&at) = crossings.get(&(inside, outside, plane)) {
            return at;
        }
        let at = arena_index(self.vertices.len());
        let (Some(&front), Some(&behind)) = (
            self.vertices.get(inside as usize),
            self.vertices.get(outside as usize),
        ) else {
            return inside;
        };
        let s = d_in / (d_in - d_out);
        #[expect(
            clippy::cast_possible_truncation,
            reason = "a world position is an f32"
        )]
        let lerp = |p: f32, q: f32| (f64::from(p) + s * (f64::from(q) - f64::from(p))) as f32;
        let ([px, py, pz], [qx, qy, qz]) = (front.position, behind.position);
        let position = [lerp(px, qx), lerp(py, qy), lerp(pz, qz)];
        // A list-ranked vertex's apex is its rank sphere's, which the crossing shares; any
        // other vertex's is its own position (`own_apex`).
        let mut apex = self.apex.get(inside as usize).copied().unwrap_or_default();
        if front.list_rank == 0 || front.flags & VERTEX_FLAG_LINE != 0 {
            apex.apex = own_apex(&front, position, None);
        }
        self.vertices.push(SodVertex { position, ..front });
        self.apex.push(apex);
        crossings.insert((inside, outside, plane), at);
        at
    }

    /// Empties every list, keeping the allocations.
    fn clear(&mut self) {
        self.vertices.clear();
        self.apex.clear();
        self.indices.clear();
        self.edges.clear();
        self.ends.clear();
    }

    /// Appends `slice`'s vertex window, rebased indices and rebased outline, and returns the
    /// slice as the stream addresses it. A slice from the first un-baked slice's offset on must be
    /// the whole slice of an un-baked node, whose geometry is its shared mesh where it stands.
    fn append(
        &mut self,
        source: &WorldSource<'_>,
        slice: GpuMeshSlice,
    ) -> Result<GpuMeshSlice, SliceOutsideSource> {
        // From the first un-baked slice on, offsets are virtual: a slice there that is not a
        // whole un-baked one is not the source's, even an empty one the baked arenas would hold.
        if let Some(&(first, _)) = source.unbaked_slices.slices.first()
            && slice.index_offset >= first.index_offset
        {
            let node = source.unbaked_node(slice).ok_or(SliceOutsideSource)?;
            if !crate::pilot::counting() {
                return self.append_unbaked(source, node, slice);
            }
            let before = (self.vertices.len(), self.indices.len(), self.edges.len());
            let started = std::time::Instant::now();
            let out = self.append_unbaked(source, node, slice)?;
            let took = started.elapsed().as_nanos() as u64;
            let v = (self.vertices.len() - before.0) as u64;
            let i = (self.indices.len() - before.1) as u64;
            let e = (self.edges.len() - before.2) as u64;
            let ranked = source
                .unbaked
                .meshes
                .get(node.mesh as usize)
                .is_some_and(|m| {
                    m.rank_sphere.is_some()
                        || slice.is_decal
                        || m.vertices
                            .iter()
                            .any(|v| v.flags & (VERTEX_FLAG_LINE | VERTEX_FLAG_DISC) != 0)
                });
            let mesh_bytes =
                v * (size_of::<SodVertex>() + size_of::<ApexVertex>()) as u64 + 4 * (i + e);
            let fresh = crate::pilot::SEEN.with(|s| s.borrow_mut().insert(node.mesh));
            if crate::pilot::EVER.with(|s| s.borrow_mut().insert(node.mesh)) {
                crate::pilot::EVER_BYTES.with(|b| *b.borrow_mut() += mesh_bytes);
            }
            let ever = crate::pilot::EVER_BYTES.with(|b| *b.borrow());
            crate::pilot::with(|p| {
                p.unbaked_ns += took;
                p.unbaked_nodes += 1;
                p.unbaked_meshes += u64::from(fresh);
                p.unbaked_vertices += v;
                p.unbaked_indices += i;
                p.unbaked_edges += e;
                p.mesh_bytes_seen = ever;
                if ranked {
                    p.ranked_nodes += 1;
                    p.ranked_vertices += v;
                    p.ranked_indices += i;
                    p.ranked_edges += e;
                }
            });
            return Ok(out);
        }
        let indices = window(source.indices, slice.index_offset, slice.index_count)?;
        let edges = window(source.edges, slice.edge_offset, slice.edge_count)?;
        // The vertices the slice's triangles name, as one contiguous window: a triangle's
        // outline edge joins two of its own vertices, so the outline needs no more.
        let first = indices.iter().copied().min().unwrap_or(0);
        let end = match indices.iter().copied().max() {
            Some(last) => last.checked_add(1).ok_or(SliceOutsideSource)?,
            None => 0,
        };
        let range = first as usize..end as usize;
        let vertices = source
            .vertices
            .get(range.clone())
            .ok_or(SliceOutsideSource)?;
        if source
            .apex
            .is_some_and(|apex| apex.get(range.clone()).is_none())
        {
            return Err(SliceOutsideSource);
        }

        let streamed = GpuMeshSlice {
            index_offset: arena_index(self.indices.len()),
            index_count: slice.index_count,
            is_decal: slice.is_decal,
            edge_offset: arena_index(self.edges.len()),
            edge_count: slice.edge_count,
        };
        // Moving a window by `landed - first` takes each of its vertex numbers to where the
        // vertex landed; no number is below `first`, and every outline number is in the window.
        let landed = arena_index(self.vertices.len());
        let rebase = |at: u32| {
            let at = at.checked_sub(first)?;
            at.checked_add(landed)
        };
        if edges.iter().any(|&at| !(first..end).contains(&at)) {
            return Err(SliceOutsideSource);
        }
        // Rebase into temporaries first, so an overflow leaves the stream unchanged.
        let rebased_indices = indices
            .iter()
            .map(|&at| rebase(at).ok_or(SliceOutsideSource))
            .collect::<Result<Vec<_>, _>>()?;
        let rebased_edges = edges
            .iter()
            .map(|&at| rebase(at).ok_or(SliceOutsideSource))
            .collect::<Result<Vec<_>, _>>()?;
        self.indices.extend(rebased_indices);
        self.edges.extend(rebased_edges);
        if crate::pilot::counting() {
            crate::pilot::with(|p| {
                p.baked_slices += 1;
                p.baked_vertices += vertices.len() as u64;
                p.baked_indices += u64::from(slice.index_count);
                p.baked_edges += u64::from(slice.edge_count);
            });
        }
        self.vertices.extend_from_slice(vertices);
        let streamed_apex = self.apex.len();
        match source.apex {
            Some(apex) => self
                .apex
                .extend(apex_vertices(apex, range.clone(), source.prop_runs)),
            None => self.apex.extend(shaped(
                own_apexes_of(source.vertices, range.clone(), source.rank_spheres),
                range.clone(),
                source.prop_runs,
            )),
        }
        if let Some(stream) = self.apex.get_mut(streamed_apex..) {
            mark_terrain(stream, range, source.terrain);
        }
        Ok(streamed)
    }

    /// Appends un-baked `node`'s shared mesh at its placement, as the bake would have put it
    /// in the source and [`Self::append`] would copy it: its vertices placed by
    /// [`placed_position`], their apexes by the one rule ([`own_apex`]) and its shape word.
    fn append_unbaked(
        &mut self,
        source: &WorldSource<'_>,
        node: &UnbakedNode,
        slice: GpuMeshSlice,
    ) -> Result<GpuMeshSlice, SliceOutsideSource> {
        let mesh = source
            .unbaked
            .meshes
            .get(node.mesh as usize)
            .ok_or(SliceOutsideSource)?;
        let outline = source
            .unbaked_slices
            .outlines
            .get(node.mesh as usize)
            .ok_or(SliceOutsideSource)?;
        let streamed = GpuMeshSlice {
            index_offset: arena_index(self.indices.len()),
            edge_offset: arena_index(self.edges.len()),
            ..slice
        };
        let landed = arena_index(self.vertices.len());
        // Rebase into temporaries first, so an overflow leaves the stream unchanged.
        let indices = mesh
            .indices
            .iter()
            .map(|&at| at.checked_add(landed).ok_or(SliceOutsideSource))
            .collect::<Result<Vec<_>, _>>()?;
        let edges = outline
            .iter()
            .map(|&at| at.checked_add(landed).ok_or(SliceOutsideSource))
            .collect::<Result<Vec<_>, _>>()?;
        self.indices.extend(indices);
        self.edges.extend(edges);
        let place = |at: [f32; 3]| placed_position(at, node.pos, node.base_y);
        let sphere = mesh
            .rank_sphere
            .map(|(centre, radius)| (place(centre), radius));
        let prop_shape = u32::from(mesh.shape).saturating_add(1);
        for v in &mesh.vertices {
            let position = place(v.position);
            self.vertices.push(SodVertex { position, ..*v });
            self.apex.push(ApexVertex {
                apex: own_apex(v, position, sphere),
                prop_shape,
                terrain: 0,
            });
        }
        Ok(streamed)
    }
}

/// The planes [`WorldStream::restage`] cuts the world at on the CPU before the shader snaps
/// its vertices to their pixels, for the world's own vertices (world coordinates): the GPU's
/// own near plane, `w = near` in clip space, and `PLAYONE`'s four side planes.
///
/// The GPU would clip a snapped vertex's edge to a vertex behind the eye: a far vertex's
/// sub-pixel snap is metres sideways, which turns the near part of the edge by many rows
/// (`research/parity/drawing/truncated-vertices.md` section 2). Cut first, the snap moves only vertices
/// in front of the eye, by under a pixel. The side planes keep most crossings off the eye:
/// crossings on the near plane, a tenth of a metre ahead, drew a ragged edge on `intro` 2432
/// (`research/parity/drawing/truncated-vertices.md` section 2; the mechanism is inferred), and one on a
/// side plane lies off the view, where `PLAYONE`'s own do.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct EyeClip {
    /// The eye, in world coordinates.
    pub eye: [f64; 3],
    /// The projection's `w` row over eye-relative coordinates (`rotation_proj`'s fourth row).
    pub w_row: [f64; 4],
    /// The near plane's `w` (`CameraController::near_clip`).
    pub near: f64,
    /// The projection's `x` row over eye-relative coordinates (`rotation_proj`'s first row).
    pub x_row: [f64; 4],
    /// The projection's `y` row over eye-relative coordinates (`rotation_proj`'s second row).
    pub y_row: [f64; 4],
    /// Where the side planes lie, as `x / w` and `y / w` ([`SIDE_PIXELS`] from the centre).
    pub side: [f64; 2],
}

/// How far `PLAYONE`'s side planes, `x' = ±z'` and `y' = ±z'`, lie from the projection
/// centre in pixels: its projector draws a view point at `x' · 256 / z'`
/// (`research/playone-exe/sod-vm-spans.md#the-clip-volume-has-no-near-plane`).
pub(crate) const SIDE_PIXELS: f64 = 256.0;

/// How many planes [`EyeClip::sides`] gives.
const PLANES: usize = 5;

impl EyeClip {
    /// The clip coordinate `row` gives world point `position`.
    fn row(&self, row: [f64; 4], position: [f32; 3]) -> f64 {
        let [a, b, c, d] = row;
        let [x, y, z] = position.map(f64::from);
        a * (x - self.eye[0]) + b * (y - self.eye[1]) + c * (z - self.eye[2]) + d
    }

    /// Where world point `position` lies against each plane the cut takes, inside at 0 or
    /// above: first the eye plane, `w = near`, then `PLAYONE`'s four side planes (`side`).
    fn sides(&self, position: [f32; 3]) -> [f64; PLANES] {
        let w = self.row(self.w_row, position);
        let x = self.row(self.x_row, position);
        let y = self.row(self.y_row, position);
        let [gx, gy] = self.side;
        [
            w - self.near,
            gx * w - x,
            gx * w + x,
            gy * w - y,
            gy * w + y,
        ]
    }

    /// Whether world point `position` lies inside every plane [`Self::sides`] gives.
    fn inside(&self, position: [f32; 3]) -> bool {
        self.sides(position).iter().all(|&d| d >= 0.0)
    }

    /// Whether a triangle or edge with vertex `v` may be cut: not a screen-space line corner
    /// or disc, whose vertices place one another.
    #[must_use]
    fn cuts(v: &SodVertex) -> bool {
        v.flags & (VERTEX_FLAG_LINE | VERTEX_FLAG_DISC) == 0
    }
}

/// `source[offset..offset + count]`, or an error when it leaves `source`.
fn window(source: &[u32], offset: u32, count: u32) -> Result<&[u32], SliceOutsideSource> {
    let start = offset as usize;
    let end = start
        .checked_add(count as usize)
        .ok_or(SliceOutsideSource)?;
    source.get(start..end).ok_or(SliceOutsideSource)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::GpuModel;
    use stunt_core::contracts::{NodeKind, SodModelIr, VisibilityCondition};

    /// No props kept out of a fixture's mesh, and no slices for them.
    static NO_PROPS: UnbakedProps = UnbakedProps {
        meshes: Vec::new(),
        nodes: Vec::new(),
    };
    static NO_SLICES: UnbakedSlices = UnbakedSlices {
        outlines: Vec::new(),
        slices: Vec::new(),
    };

    /// A model of quads, one mesh node each: every vertex has a position of its own, each
    /// quad on four vertices of its own.
    struct Fixture {
        ir: SodModelIr,
    }

    impl Fixture {
        fn new() -> Self {
            Self {
                ir: SodModelIr::new("FIXTURE"),
            }
        }

        fn quads(&mut self, name: &'static str, count: u32, is_decal: bool) {
            let first_vertex = arena_index(self.ir.vertices.len());
            let first_index = arena_index(self.ir.indices.len());
            for quad in 0..count {
                let corner = first_vertex + 4 * quad;
                for k in 0..4 {
                    let number = corner + k;
                    self.ir.vertices.push(SodVertex {
                        position: [number as f32, (number * number) as f32, -(number as f32)],
                        normal: [0.0, 0.0, 1.0],
                        palette_index: u8::try_from(number).expect("small"),
                        flags: 0,
                        scenery_class: 0,
                        decal_tie: 0,
                        list_rank: 0,
                        floor_bias: 0.0,
                        true_colour: [0; 4],
                        smooth_normal: [0; 4],
                    });
                }
                self.ir.indices.extend([
                    corner,
                    corner + 1,
                    corner + 2,
                    corner,
                    corner + 2,
                    corner + 3,
                ]);
            }
            self.ir.allocate_node(
                name,
                None,
                [0.0; 16],
                VisibilityCondition::Always,
                NodeKind::Mesh {
                    vertex_offset: first_vertex,
                    vertex_count: 4 * count,
                    index_offset: first_index,
                    index_count: 6 * count,
                    is_decal,
                },
            );
        }

        /// Ground, base and decal nodes in the order the stream appends them: two ground
        /// quads, a base quad, a base node of two quads, then a decal quad.
        fn world() -> Self {
            let mut fixture = Self::new();
            fixture.quads("WORLD_GROUND", 1, false);
            fixture.quads("WORLD_GROUND", 1, false);
            fixture.quads("WORLD_BASE", 1, false);
            fixture.quads("WORLD_BASE", 2, false);
            fixture.quads("WORLD_DECAL", 1, true);
            fixture
        }

        /// An apex that is not each vertex's position, so a copied window shows.
        fn apex(&self) -> Vec<Apex> {
            (0..self.ir.vertices.len())
                .map(|n| [n as f32, 100.0 + n as f32, 0.5, 0.0])
                .collect()
        }
    }

    /// The planned world of `ir`: its outline list, and each node's slice, as a buffer holding
    /// the whole world would draw them.
    fn planned(ir: &SodModelIr) -> (Vec<u32>, Vec<GpuMeshSlice>) {
        let (model, edges, _) = GpuModel::plan_outlined(ir, &NO_PROPS, |_| true);
        let slices = model.nodes.iter().filter_map(|node| node.mesh).collect();
        (edges, slices)
    }

    type Lists = (Vec<GpuMeshSlice>, Vec<GpuMeshSlice>, Vec<GpuMeshSlice>);

    /// Restages `stream` from a ground, a base and a decal list, and returns the lists as they
    /// then address the stream.
    fn rebuild(
        stream: &mut WorldStream,
        source: &WorldSource<'_>,
        ground: impl IntoIterator<Item = GpuMeshSlice>,
        base: impl IntoIterator<Item = GpuMeshSlice>,
        decals: impl IntoIterator<Item = GpuMeshSlice>,
    ) -> Result<Lists, SliceOutsideSource> {
        let mut lists: Lists = (
            ground.into_iter().collect(),
            base.into_iter().collect(),
            decals.into_iter().collect(),
        );
        stream.restage(source, &mut [&mut lists.0, &mut lists.1, &mut lists.2], &[])?;
        Ok(lists)
    }

    fn bytes<T: bytemuck::Pod>(values: &[T]) -> &[u8] {
        bytemuck::cast_slice(values)
    }

    /// The vertices numbered by `buffer[offset..offset + count]`.
    fn drawn(buffer: &[u32], offset: u32, count: u32, vertices: &[SodVertex]) -> Vec<SodVertex> {
        buffer[offset as usize..(offset + count) as usize]
            .iter()
            .map(|&at| vertices[at as usize])
            .collect()
    }

    #[test]
    fn streaming_every_node_reproduces_the_whole_mesh_byte_for_byte() {
        let fixture = Fixture::world();
        let ir = &fixture.ir;
        let apex = fixture.apex();
        let (edges, slices) = planned(ir);
        assert_eq!(slices.len(), 5);
        assert!(!edges.is_empty());
        let source = WorldSource {
            vertices: &ir.vertices,
            apex: Some(&apex),
            rank_spheres: &[],
            indices: &ir.indices,
            edges: &edges,
            prop_runs: &[],
            terrain: &[],
            unbaked: &NO_PROPS,
            unbaked_slices: &NO_SLICES,
        };
        let mut stream = WorldStream::default();
        let (ground, base, decals) = rebuild(
            &mut stream,
            &source,
            slices[..2].iter().copied(),
            slices[2..4].iter().copied(),
            slices[4..].iter().copied(),
        )
        .expect("every slice is the source's");

        assert_eq!(bytes(&stream.vertices), bytes(&ir.vertices));
        let whole_apex: Vec<ApexVertex> = apex_vertices(&apex, 0..apex.len(), &[]).collect();
        assert_eq!(bytes(&stream.apex), bytes(&whole_apex));
        assert_eq!(bytes(&stream.indices), bytes(&ir.indices));
        assert_eq!(bytes(&stream.edges), bytes(&edges));
        // Every slice lands where it lies in the whole mesh, so each draws the same index range.
        assert_eq!(ground, slices[..2]);
        assert_eq!(base, slices[2..4]);
        assert_eq!(decals, slices[4..]);
        assert!(decals.iter().all(|slice| slice.is_decal));
    }

    #[test]
    fn a_frame_streams_the_slices_it_draws_with_rebased_ranges() {
        let fixture = Fixture::world();
        let ir = &fixture.ir;
        let apex = fixture.apex();
        let (edges, slices) = planned(ir);
        let source = WorldSource {
            vertices: &ir.vertices,
            apex: Some(&apex),
            rank_spheres: &[],
            indices: &ir.indices,
            edges: &edges,
            prop_runs: &[],
            terrain: &[],
            unbaked: &NO_PROPS,
            unbaked_slices: &NO_SLICES,
        };
        // The second ground slice only (the first is culled); both base slices, last sibling
        // first; the decal.
        let (ground, base, decals) = ([slices[1]], [slices[3], slices[2]], [slices[4]]);
        let mut stream = WorldStream::default();
        let (ground, base, decals) =
            rebuild(&mut stream, &source, ground, base, decals).expect("held");

        // Ground quad (4 vertices), the two-quad base node (8), a base quad (4), the decal
        // quad (4).
        assert_eq!(stream.vertices.len(), 4 + 8 + 4 + 4);
        assert_eq!(stream.apex.len(), stream.vertices.len());
        let all: Vec<GpuMeshSlice> = [&ground, &base, &decals]
            .into_iter()
            .flatten()
            .copied()
            .collect();
        assert_eq!(
            all.iter().map(|s| s.index_offset).collect::<Vec<_>>(),
            [0, 6, 18, 24],
            "slices lie back to back"
        );
        assert_eq!(
            all.iter().map(|s| s.edge_offset).collect::<Vec<_>>(),
            [0, 8, 24, 32]
        );
        let end = |vertices, indices, edges| StreamEnd {
            vertices,
            indices,
            edges,
        };
        assert_eq!(
            stream.ends,
            [
                end(4, 6, 8),
                end(12, 18, 24),
                end(16, 24, 32),
                end(20, 30, 40)
            ],
            "each slice's end, in stream order"
        );
        // Each streamed slice draws the same vertices, whole and in order, as its source.
        let sources = [slices[1], slices[3], slices[2], slices[4]];
        for (streamed, original) in all.iter().zip(&sources) {
            assert_eq!(streamed.is_decal, original.is_decal);
            assert_eq!(
                drawn(
                    &stream.indices,
                    streamed.index_offset,
                    streamed.index_count,
                    &stream.vertices
                ),
                drawn(
                    &ir.indices,
                    original.index_offset,
                    original.index_count,
                    &ir.vertices
                )
            );
            assert_eq!(
                drawn(
                    &stream.edges,
                    streamed.edge_offset,
                    streamed.edge_count,
                    &stream.vertices
                ),
                drawn(
                    &edges,
                    original.edge_offset,
                    original.edge_count,
                    &ir.vertices
                )
            );
        }
        // The base quad at source vertices 8..12 follows the ground quad (4) and the two-quad
        // node (8): it lands at 12, so its indices drop 8 and gain 12.
        assert_eq!(stream.indices[18..24], [12, 13, 14, 12, 14, 15]);
    }

    #[test]
    fn each_streamed_vertex_carries_the_shape_word_of_its_source_vertex() {
        let fixture = Fixture::world();
        let ir = &fixture.ir;
        let apex = fixture.apex();
        let (edges, slices) = planned(ir);
        // Vertices 8..12 (the base quad) are shape 5, 12..14 and 14..20 shape 6 and 4.
        let runs = [
            PropRun {
                first: 8,
                end: 12,
                shape: 5,
            },
            PropRun {
                first: 12,
                end: 14,
                shape: 6,
            },
            PropRun {
                first: 14,
                end: 20,
                shape: 4,
            },
        ];
        let source = WorldSource {
            vertices: &ir.vertices,
            apex: Some(&apex),
            rank_spheres: &[],
            indices: &ir.indices,
            edges: &edges,
            prop_runs: &runs,
            terrain: &[],
            unbaked: &NO_PROPS,
            unbaked_slices: &NO_SLICES,
        };
        let mut stream = WorldStream::default();
        // Ground 4..8 (no run), then base 12..20, then base 8..12.
        rebuild(
            &mut stream,
            &source,
            [slices[1]],
            [slices[3], slices[2]],
            [],
        )
        .expect("held");
        let words: Vec<u32> = stream.apex.iter().map(|v| v.prop_shape).collect();
        let expected = [0, 0, 0, 0, 7, 7, 5, 5, 5, 5, 5, 5, 6, 6, 6, 6];
        assert_eq!(words, expected);
        // The apex positions are the source's, in streamed order.
        assert_eq!(stream.apex[4].apex, apex[12]);
        assert_eq!(stream.apex[12].apex, apex[8]);
    }

    #[test]
    fn a_rebuild_replaces_the_last_frame_and_keeps_its_room() {
        let fixture = Fixture::world();
        let ir = &fixture.ir;
        let apex = fixture.apex();
        let (edges, slices) = planned(ir);
        let source = WorldSource {
            vertices: &ir.vertices,
            apex: Some(&apex),
            rank_spheres: &[],
            indices: &ir.indices,
            edges: &edges,
            prop_runs: &[],
            terrain: &[],
            unbaked: &NO_PROPS,
            unbaked_slices: &NO_SLICES,
        };
        let mut stream = WorldStream::default();
        rebuild(&mut stream, &source, slices.iter().copied(), [], []).expect("held");
        let room = (
            stream.vertices.capacity(),
            stream.indices.capacity(),
            stream.edges.capacity(),
        );
        let (ground, base, decals) =
            rebuild(&mut stream, &source, [slices[0]], [], []).expect("held");
        assert_eq!(stream.vertices.len(), 4);
        assert_eq!(stream.indices, [0, 1, 2, 0, 2, 3]);
        assert_eq!(ground.len(), 1);
        assert!(base.is_empty() && decals.is_empty());
        assert_eq!(
            room,
            (
                stream.vertices.capacity(),
                stream.indices.capacity(),
                stream.edges.capacity()
            ),
            "never shrinks"
        );
    }

    #[test]
    fn a_slice_outside_the_source_leaves_the_stream_empty() {
        let fixture = Fixture::world();
        let ir = &fixture.ir;
        let apex = fixture.apex();
        let (edges, slices) = planned(ir);
        let source = WorldSource {
            vertices: &ir.vertices,
            apex: Some(&apex),
            rank_spheres: &[],
            indices: &ir.indices,
            edges: &edges,
            prop_runs: &[],
            terrain: &[],
            unbaked: &NO_PROPS,
            unbaked_slices: &NO_SLICES,
        };
        let mut stream = WorldStream::default();
        let past_indices = GpuMeshSlice {
            index_offset: arena_index(ir.indices.len()),
            index_count: 3,
            ..slices[0]
        };
        let past_edges = GpuMeshSlice {
            edge_offset: arena_index(edges.len()),
            edge_count: 2,
            ..slices[0]
        };
        for bad in [past_indices, past_edges] {
            let staged = rebuild(&mut stream, &source, [slices[0]], [bad], []);
            assert_eq!(staged, Err(SliceOutsideSource));
            assert!(stream.vertices.is_empty() && stream.indices.is_empty());
            assert!(stream.apex.is_empty() && stream.edges.is_empty());
        }
        // An outline edge joining a vertex outside the slice's triangles is not the slice's.
        let mut stray = edges.clone();
        stray[0] = 23;
        let source = WorldSource {
            edges: &stray,
            ..source
        };
        assert_eq!(
            rebuild(&mut stream, &source, [slices[0]], [], []),
            Err(SliceOutsideSource)
        );
    }

    #[test]
    fn restaging_lists_in_place_equals_one_rebuild_of_their_concatenation() {
        let fixture = Fixture::world();
        let ir = &fixture.ir;
        let apex = fixture.apex();
        let (edges, slices) = planned(ir);
        let source = WorldSource {
            vertices: &ir.vertices,
            apex: Some(&apex),
            rank_spheres: &[],
            indices: &ir.indices,
            edges: &edges,
            prop_runs: &[],
            terrain: &[],
            unbaked: &NO_PROPS,
            unbaked_slices: &NO_SLICES,
        };
        // The renderer's lists: ground, base, decals, then a walk step's base and decals.
        let mut lists = [
            vec![slices[1]],
            vec![slices[3], slices[2]],
            vec![slices[4]],
            vec![slices[2]],
            vec![slices[4], slices[4]],
        ];
        let mut stream = WorldStream::default();
        let mut refs: Vec<&mut Vec<GpuMeshSlice>> = lists.iter_mut().collect();
        stream.restage(&source, &mut refs, &[]).expect("held");

        let all: Vec<GpuMeshSlice> = [1, 3, 2, 4, 2, 4, 4].map(|n| slices[n]).to_vec();
        let mut once = WorldStream::default();
        let flat = rebuild(&mut once, &source, all.iter().copied(), [], [])
            .expect("held")
            .0;
        assert_eq!(bytes(&stream.vertices), bytes(&once.vertices));
        assert_eq!(bytes(&stream.apex), bytes(&once.apex));
        assert_eq!(stream.indices, once.indices);
        assert_eq!(stream.edges, once.edges);
        // The lists, taken in order, are the slices of the one rebuild, each draws as before.
        let restaged: Vec<GpuMeshSlice> = lists.iter().flatten().copied().collect();
        assert_eq!(restaged, flat);
        assert_eq!(
            lists.iter().map(Vec::len).collect::<Vec<_>>(),
            [1, 2, 1, 1, 2],
            "no list gains or loses a slice"
        );
    }

    #[test]
    fn a_slice_outside_the_source_in_the_last_list_leaves_every_list_as_it_was() {
        let fixture = Fixture::world();
        let ir = &fixture.ir;
        let apex = fixture.apex();
        let (edges, slices) = planned(ir);
        let source = WorldSource {
            vertices: &ir.vertices,
            apex: Some(&apex),
            rank_spheres: &[],
            indices: &ir.indices,
            edges: &edges,
            prop_runs: &[],
            terrain: &[],
            unbaked: &NO_PROPS,
            unbaked_slices: &NO_SLICES,
        };
        let past_indices = GpuMeshSlice {
            index_offset: arena_index(ir.indices.len()),
            ..slices[0]
        };
        let mut lists = [vec![slices[3]], vec![slices[1], past_indices]];
        let before = lists.clone();
        let mut stream = WorldStream::default();
        let mut refs: Vec<&mut Vec<GpuMeshSlice>> = lists.iter_mut().collect();
        assert_eq!(
            stream.restage(&source, &mut refs, &[]),
            Err(SliceOutsideSource)
        );
        assert!(stream.vertices.is_empty() && stream.indices.is_empty());
        assert_eq!(lists, before);
    }

    #[test]
    fn an_apex_left_out_is_each_vertexs_own_with_its_shape_word() {
        use stunt_core::contracts::RankSphere;

        let mut fixture = Fixture::world();
        // List-ranked vertices in two spheres, the second given first as a world may.
        for vertex in &mut fixture.ir.vertices[6..14] {
            vertex.list_rank = 1;
        }
        fixture.ir.rank_spheres = vec![
            RankSphere {
                vertices: 10..14,
                centre: [1.0, 2.0, 3.0],
                radius: 4.0,
            },
            RankSphere {
                vertices: 6..10,
                centre: [-1.0, 0.5, 0.0],
                radius: 2.0,
            },
        ];
        let ir = &fixture.ir;
        let own = crate::outline::own_apexes(ir);
        assert!(own.iter().any(|apex| apex[3].to_bits() == 4.0f32.to_bits()));
        let (edges, slices) = planned(ir);
        let runs = [PropRun {
            first: 12,
            end: 20,
            shape: 3,
        }];
        let owned = StreamSource::new(
            ir.vertices.clone(),
            ir.indices.clone(),
            edges,
            runs.to_vec(),
            ir.rank_spheres.clone(),
        );
        let given = WorldSource {
            apex: Some(&own),
            ..owned.source()
        };
        let (mut stream, mut copied) = (WorldStream::default(), WorldStream::default());
        let lists = || (slices[1..5].iter().rev().copied(), [], []);
        let (ground, base, decals) = lists();
        rebuild(&mut stream, &owned.source(), ground, base, decals).expect("held");
        let (ground, base, decals) = lists();
        rebuild(&mut copied, &given, ground, base, decals).expect("held");
        assert_eq!(bytes(&stream.apex), bytes(&copied.apex));
        assert!(stream.apex.iter().any(|v| v.prop_shape == 4));
        assert!(
            stream
                .apex
                .iter()
                .any(|v| v.apex[3].to_bits() == 2.0f32.to_bits())
        );
    }

    /// A vertex at `position` with `flags` and list rank `rank`.
    fn prop_vertex(position: [f32; 3], flags: u8, rank: u32) -> SodVertex {
        SodVertex {
            position,
            normal: [0.0, 1.0, 0.0],
            palette_index: 7,
            flags,
            scenery_class: stunt_core::contracts::SCENERY_PROP,
            decal_tie: 0,
            list_rank: rank,
            floor_bias: 0.0,
            true_colour: [0; 4],
            smooth_normal: [0; 4],
        }
    }

    /// A world whose gated props are kept out of its mesh, and the props: two placements of
    /// a ranked mesh with a line triangle, back to back, a baked ground quad of the same shape
    /// with its own rank sphere, then a decal placement of a mesh with a disc rim vertex.
    /// Each placement's height and the ground height round differently when regrouped.
    fn unbaked_world() -> (SodModelIr, Vec<PropRun>, UnbakedProps) {
        use stunt_core::contracts::{VERTEX_FLAG_DISC, VERTEX_FLAG_LINE};
        use stunt_core::world::SharedMesh;

        let mut fixture = Fixture::new();
        fixture.quads("WORLD_BASE", 1, false);
        let ir = &mut fixture.ir;
        let lod = ir.allocate_node(
            "WORLD_LOD",
            None,
            [0.0; 16],
            VisibilityCondition::LodDistanceSq(1.0e6),
            NodeKind::TransformGroup,
        );
        let empty = |ir: &SodModelIr, is_decal| NodeKind::Mesh {
            vertex_offset: arena_index(ir.vertices.len()),
            vertex_count: 0,
            index_offset: arena_index(ir.indices.len()),
            index_count: 0,
            is_decal,
        };
        let always = VisibilityCondition::Always;
        let kind = empty(ir, false);
        let first = ir.allocate_node("WORLD_GATED", Some(lod), [0.0; 16], always, kind);
        let kind = empty(ir, false);
        let second = ir.allocate_node("WORLD_GATED", Some(lod), [0.0; 16], always, kind);
        fixture.quads("WORLD_GROUND", 1, false);
        let ir = &mut fixture.ir;
        for v in &mut ir.vertices[4..8] {
            v.list_rank = 1;
        }
        ir.rank_spheres.push(RankSphere {
            vertices: 4..8,
            centre: [9.0, 9.0, 9.0],
            radius: 0.5,
        });
        let kind = empty(ir, true);
        let decal = ir.allocate_node("WORLD_GATED", Some(lod), [0.0; 16], always, kind);
        let runs = vec![PropRun {
            first: 4,
            end: 8,
            shape: 0x21,
        }];

        let ranked = SharedMesh {
            shape: 0x21,
            vertices: vec![
                prop_vertex([-1.0, 0.5, 0.0], 0, 1),
                prop_vertex([1.0, 0.5, 0.0], 0, 2),
                prop_vertex([0.0, 3.0, 0.0], 0, 3),
                prop_vertex([0.0, 3.0, -1.0], 0, 0),
                prop_vertex([0.0, 1.0, 0.0], VERTEX_FLAG_LINE, 4),
                prop_vertex([0.5, 1.0, 0.0], VERTEX_FLAG_LINE, 4),
                prop_vertex([0.5, 2.0, 0.0], VERTEX_FLAG_LINE, 4),
            ],
            indices: vec![0, 1, 2, 0, 2, 3, 4, 5, 6],
            rank_sphere: Some(([0.0, 2.0, 0.0], 3.0)),
        };
        let disc = SharedMesh {
            shape: 0x22,
            vertices: vec![
                prop_vertex([-1.0, 0.0, 0.0], 0, 0),
                prop_vertex([1.0, 0.0, 0.0], 0, 0),
                prop_vertex([0.0, 0.0, 1.0], 0, 0),
                prop_vertex([0.0, 0.0, -1.0], VERTEX_FLAG_DISC, 0),
            ],
            indices: vec![0, 1, 2, 1, 0, 3],
            rank_sphere: None,
        };
        let base_y = 0.1;
        let node = |node, mesh, pos, rank_sphere_at| UnbakedNode {
            node,
            mesh,
            pos,
            base_y,
            rank_sphere_at,
        };
        let props = UnbakedProps {
            meshes: vec![ranked, disc],
            nodes: vec![
                node(first, 0, [20.0, 5.1, 0.0], 0),
                node(second, 0, [30.0, 5.1, -2.0], 0),
                node(decal, 1, [-40.0, 7.3, 4.0], 1),
            ],
        };
        (fixture.ir, runs, props)
    }

    /// Streams every node's slice of `model`, in node order, from `source`.
    fn stream_every_node(model: &GpuModel, source: &WorldSource<'_>) -> (WorldStream, Lists) {
        let mut stream = WorldStream::default();
        let slices = model.nodes.iter().filter_map(|node| node.mesh);
        let lists = rebuild(&mut stream, source, slices, [], []).expect("every slice is held");
        (stream, lists)
    }

    /// The owned source of `ir`, its outline `edges` and `runs`, with `props` kept out of it.
    fn source_of(
        ir: &SodModelIr,
        edges: Vec<u32>,
        runs: Vec<PropRun>,
        props: UnbakedProps,
        unbaked_slices: UnbakedSlices,
    ) -> StreamSource {
        StreamSource {
            unbaked: props,
            unbaked_slices,
            ..StreamSource::new(
                ir.vertices.clone(),
                ir.indices.clone(),
                edges,
                runs,
                ir.rank_spheres.clone(),
            )
        }
    }

    /// An un-baked world plans and streams as the world baked from it does: the same boxes,
    /// disc flags and slice sizes, and byte for byte the same streamed vertices, apexes,
    /// indices and outline. `stunt_core`'s identity test proves the bake is that world.
    #[test]
    fn an_unbaked_world_streams_byte_for_byte_as_its_baked_world() {
        let keep = crate::outline::outlines;
        let (ir, runs, props) = unbaked_world();
        let (peak, pos, base_y) = (3.0f32, 5.1f32, 0.1f32);
        assert_ne!(
            peak + pos + base_y,
            peak + (pos + base_y),
            "the fixture must tell the two groupings apart"
        );
        let (baked, baked_runs) = props.expand(&ir, &runs);
        assert!(baked.vertices.len() > ir.vertices.len());

        let (model, edges, unbaked_slices) = GpuModel::plan_outlined(&ir, &props, keep);
        let (baked_model, baked_edges, none) = GpuModel::plan_outlined(&baked, &NO_PROPS, keep);
        assert!(none.slices.is_empty());
        assert_eq!(unbaked_slices.slices.len(), 3);
        assert_eq!(model.bounds, baked_model.bounds);
        assert_eq!(model.discs, baked_model.discs);
        assert!(model.discs);
        assert_eq!(model.nodes.len(), baked_model.nodes.len());
        for (node, baked_node) in model.nodes.iter().zip(&baked_model.nodes) {
            assert_eq!(node.bounds, baked_node.bounds, "{}", node.name);
            assert_eq!(node.discs, baked_node.discs, "{}", node.name);
            let size = |n: &crate::mesh::GpuNode| {
                n.mesh.map(|m| (m.index_count, m.edge_count, m.is_decal))
            };
            assert_eq!(size(node), size(baked_node), "{}", node.name);
        }

        let owned = source_of(&ir, edges, runs, props, unbaked_slices);
        let baked_source = source_of(
            &baked,
            baked_edges,
            baked_runs,
            UnbakedProps::default(),
            UnbakedSlices::default(),
        );
        let (stream, lists) = stream_every_node(&model, &owned.source());
        let (baked_stream, baked_lists) = stream_every_node(&baked_model, &baked_source.source());
        assert_eq!(bytes(&stream.vertices), bytes(&baked_stream.vertices));
        assert_eq!(bytes(&stream.apex), bytes(&baked_stream.apex));
        assert_eq!(stream.indices, baked_stream.indices);
        assert_eq!(stream.edges, baked_stream.edges);
        assert_eq!(lists, baked_lists);
        // The fixture reaches every branch the bytes depend on.
        assert!(
            stream
                .apex
                .iter()
                .any(|v| v.apex[3].to_bits() == 3.0f32.to_bits())
        );
        assert!(stream.apex.iter().any(|v| v.prop_shape == 0x23));
        assert!(!stream.edges.is_empty());
    }

    /// A slice into the un-baked props' range that is not a whole slice of one, an empty one
    /// at the first virtual offset included, is not the source's, and leaves the lists as
    /// they were.
    #[test]
    fn a_part_of_an_unbaked_slice_is_outside_the_source() {
        let (ir, runs, props) = unbaked_world();
        let (_, edges, unbaked_slices) =
            GpuModel::plan_outlined(&ir, &props, crate::outline::outlines);
        let (whole, _) = unbaked_slices.slices[1];
        let (first, _) = unbaked_slices.slices[0];
        // The first virtual slice emptied starts where both baked arenas end, so their
        // windows would hold it.
        let empty_first = GpuMeshSlice {
            index_count: 0,
            edge_count: 0,
            ..first
        };
        assert_eq!(empty_first.index_offset as usize, ir.indices.len());
        assert_eq!(empty_first.edge_offset as usize, edges.len());
        let owned = source_of(&ir, edges, runs, props, unbaked_slices);
        let source = owned.source();
        assert_eq!(
            source.cut(
                whole,
                whole.index_offset,
                whole.index_offset + whole.index_count
            ),
            None,
            "an un-baked slice is not cut"
        );
        let mut stream = WorldStream::default();
        rebuild(&mut stream, &source, [whole], [], []).expect("a whole slice is held");
        let parts = [
            GpuMeshSlice {
                index_count: whole.index_count - 3,
                ..whole
            },
            GpuMeshSlice {
                index_offset: whole.index_offset + 3,
                index_count: whole.index_count - 3,
                ..whole
            },
            GpuMeshSlice {
                edge_count: whole.edge_count - 2,
                ..whole
            },
            GpuMeshSlice {
                is_decal: !whole.is_decal,
                ..whole
            },
            empty_first,
        ];
        for part in parts {
            let mut lists = [vec![whole], vec![part]];
            let before = lists.clone();
            let mut refs: Vec<&mut Vec<GpuMeshSlice>> = lists.iter_mut().collect();
            assert_eq!(
                stream.restage(&owned.source(), &mut refs, &[]),
                Err(SliceOutsideSource),
                "{part:?}"
            );
            assert_eq!(lists, before);
            assert!(stream.vertices.is_empty() && stream.apex.is_empty());
        }
    }

    /// A `WORLD_BASE` slice of a terrain quad and two prop quads, each on four vertices of
    /// its own: a piece's outline is the run of the whole slice's outline in its vertex window.
    #[test]
    fn a_cut_at_span_ends_keeps_the_pieces_outline_run() {
        use stunt_core::contracts::{SCENERY_PROP, SCENERY_TERRAIN};

        let mut fixture = Fixture::new();
        fixture.quads("WORLD_BASE", 3, false);
        for vertex in &mut fixture.ir.vertices[..4] {
            vertex.scenery_class = SCENERY_TERRAIN;
        }
        for vertex in &mut fixture.ir.vertices[4..] {
            vertex.scenery_class = SCENERY_PROP;
        }
        let ir = &fixture.ir;
        let (model, edges, _) = GpuModel::plan_outlined(ir, &NO_PROPS, |_| true);
        let node = model.nodes.first().expect("a node");
        let whole = node.mesh.expect("a mesh");
        assert_eq!((whole.index_offset, whole.index_count), (0, 18));
        let source = WorldSource {
            vertices: &ir.vertices,
            apex: None,
            rank_spheres: &[],
            indices: &ir.indices,
            edges: &edges,
            prop_runs: &[],
            terrain: &[],
            unbaked: &NO_PROPS,
            unbaked_slices: &NO_SLICES,
        };
        // Terrain is vertices 0..4, the first prop 4..8, the second 8..12.
        let piece = |start, end| {
            source.cut(whole, start, end).map(|slice| {
                (
                    slice.index_offset,
                    slice.index_count,
                    slice.edge_offset,
                    slice.edge_count,
                )
            })
        };
        assert_eq!(piece(0, 6), Some((0, 6, 0, 8)));
        assert_eq!(piece(6, 12), Some((6, 6, 8, 8)));
        assert_eq!(piece(12, 18), Some((12, 6, 16, 8)));
        assert_eq!(
            piece(6, 6),
            Some((6, 0, 8, 0)),
            "an empty piece has no edges"
        );
        assert_eq!(piece(0, 19), None, "the run leaves the slice");
        assert_eq!(piece(2, 9), None, "an edge crosses the piece's window");
        assert_eq!(piece(12, 6), None, "the run is reversed");
    }

    /// A clip at `w = 0.1` for an eye at the origin looking down `-z` (`w = -z`).
    const LOOKING_DOWN_Z: EyeClip = EyeClip {
        eye: [0.0; 3],
        w_row: [0.0, 0.0, -1.0, 0.0],
        near: 0.1,
        x_row: [0.0; 4],
        y_row: [0.0; 4],
        side: [1.0; 2],
    };

    /// A flat vertex of terrain at `position`, of palette index `index`.
    fn ground(position: [f32; 3], index: u8) -> SodVertex {
        SodVertex {
            position,
            normal: [0.0, 1.0, 0.0],
            palette_index: index,
            flags: 0,
            scenery_class: stunt_core::contracts::SCENERY_TERRAIN,
            decal_tie: 0,
            list_rank: 0,
            floor_bias: 0.0,
            true_colour: [0; 4],
            smooth_normal: [0; 4],
        }
    }

    /// `vertices` streamed as one slice of triangles `indices` and outline `edges`, clipped at
    /// `clip`: the stream, and the slice that addresses it.
    fn clipped(
        vertices: Vec<SodVertex>,
        indices: Vec<u32>,
        edges: Vec<u32>,
        clip: Option<EyeClip>,
    ) -> (WorldStream, GpuMeshSlice) {
        let slice = GpuMeshSlice {
            index_offset: 0,
            index_count: arena_index(indices.len()),
            is_decal: false,
            edge_offset: 0,
            edge_count: arena_index(edges.len()),
        };
        let source = StreamSource::new(vertices, indices, edges, Vec::new(), Vec::new());
        let mut list = vec![slice];
        let mut stream = WorldStream::default();
        stream
            .restage(&source.source(), &mut [&mut list], &[clip])
            .expect("the slice is the source's");
        (stream, list[0])
    }

    /// The streamed triangles of `slice`, as their corners' positions.
    fn triangles(stream: &WorldStream, slice: GpuMeshSlice) -> Vec<[[f32; 3]; 3]> {
        let at = slice.index_offset as usize..(slice.index_offset + slice.index_count) as usize;
        stream.indices[at]
            .as_chunks::<3>()
            .0
            .iter()
            .map(|t| t.map(|i| stream.vertices[i as usize].position))
            .collect()
    }

    /// Twice the signed area of `t` seen from above (`+y`), whose sign is its winding.
    fn winding(t: [[f32; 3]; 3]) -> f32 {
        let [a, b, c] = t;
        (b[0] - a[0]) * (c[2] - a[2]) - (b[2] - a[2]) * (c[0] - a[0])
    }

    #[test]
    fn a_triangle_in_front_of_the_eye_streams_as_it_was() {
        let vertices = vec![
            ground([0.0, -1.0, -1.0], 7),
            ground([1.0, -1.0, -5.0], 7),
            ground([-1.0, -1.0, -5.0], 7),
        ];
        let (plain, plain_slice) = clipped(vertices.clone(), vec![0, 1, 2], vec![0, 1], None);
        let (cut, cut_slice) = clipped(vertices, vec![0, 1, 2], vec![0, 1], Some(LOOKING_DOWN_Z));
        assert_eq!(cut.vertices, plain.vertices);
        assert_eq!(cut.indices, plain.indices);
        assert_eq!(cut.edges, plain.edges);
        assert_eq!(cut_slice, plain_slice);
    }

    #[test]
    fn a_triangle_with_one_corner_behind_the_eye_is_cut_into_two_on_the_plane() {
        let vertices = vec![
            ground([0.0, -1.0, 2.0], 7),
            ground([1.0, -1.0, -5.0], 7),
            ground([-1.0, -1.0, -5.0], 7),
        ];
        let before = winding([
            vertices[0].position,
            vertices[1].position,
            vertices[2].position,
        ]);
        let (stream, slice) = clipped(vertices, vec![0, 1, 2], vec![], Some(LOOKING_DOWN_Z));
        let cut = triangles(&stream, slice);
        assert_eq!(cut.len(), 2, "a quad in front of the plane");
        for t in &cut {
            assert!(winding(*t) * before > 0.0, "the winding is kept: {t:?}");
            for p in t {
                assert!(-p[2] >= 0.1 - 1e-6, "{p:?} lies behind the plane");
            }
        }
        let crossings = &stream.vertices[3..];
        assert_eq!(crossings.len(), 2, "one crossing per cut edge");
        assert_eq!(
            stream.ends.last().map(|end| end.vertices as usize),
            Some(stream.vertices.len()),
            "a slice's crossings end with it"
        );
        for v in crossings {
            assert!(
                (-v.position[2] - 0.1).abs() < 1e-6,
                "{v:?} is not on the plane"
            );
            assert_eq!(v.palette_index, 7);
        }
        // The crossing of the edge from (0, -1, 2) to (1, -1, -5) lies on that segment.
        let x = crossings
            .iter()
            .map(|v| v.position)
            .find(|p| p[0] > 0.0)
            .expect("a crossing on the right edge");
        let s = (2.0 - x[2]) / 7.0;
        assert!(
            (x[0] - s).abs() < 1e-6 && (x[1] + 1.0).abs() < 1e-6,
            "{x:?}"
        );
    }

    #[test]
    fn a_terrain_line_cut_at_its_first_end_keeps_that_ends_edge() {
        // A patch of area 2 whose edge from corner 0 (behind the eye) to corner 1 borders
        // area 9, and whose edge from corner 1 to corner 2 borders area 1.
        let vertices = vec![
            ground([0.0, -1.0, 2.0], 7),
            ground([1.0, -1.0, -5.0], 7),
            ground([-1.0, -1.0, -5.0], 7),
        ];
        let mut source =
            StreamSource::new(vertices, vec![0, 1, 2], vec![0, 1], Vec::new(), Vec::new());
        source.terrain = vec![TerrainRun {
            first_vertex: 0,
            area: 2,
            across: vec![Some(9), Some(1), None],
        }];
        let slice = GpuMeshSlice {
            index_offset: 0,
            index_count: 3,
            is_decal: false,
            edge_offset: 0,
            edge_count: 2,
        };
        let mut list = vec![slice];
        let mut stream = WorldStream::default();
        stream
            .restage(&source.source(), &mut [&mut list], &[Some(LOOKING_DOWN_Z)])
            .expect("the slice is the source's");
        let edge = list[0].edge_offset as usize;
        let first = stream.edges[edge] as usize;
        assert_ne!(first, 0, "the first end behind the eye is replaced");
        assert_eq!(stream.apex[first].terrain, stream.apex[0].terrain);
        assert_ne!(stream.apex[first].terrain, stream.apex[1].terrain);
    }

    #[test]
    fn a_triangle_with_two_corners_behind_the_eye_keeps_one_triangle() {
        let vertices = vec![
            ground([0.0, -1.0, -5.0], 7),
            ground([1.0, -1.0, 2.0], 7),
            ground([-1.0, -1.0, 2.0], 7),
        ];
        let (stream, slice) = clipped(vertices, vec![0, 1, 2], vec![], Some(LOOKING_DOWN_Z));
        let cut = triangles(&stream, slice);
        assert_eq!(cut.len(), 1);
        assert_eq!(cut[0][0], [0.0, -1.0, -5.0]);
    }

    #[test]
    fn a_triangle_is_cut_at_the_side_planes_too() {
        // Side planes at |x| = w and |y| = w for an eye looking down -z.
        let clip = EyeClip {
            x_row: [1.0, 0.0, 0.0, 0.0],
            y_row: [0.0, 1.0, 0.0, 0.0],
            ..LOOKING_DOWN_Z
        };
        let inside = |p: [f32; 3]| {
            let w = -p[2];
            w >= 0.1 - 1e-5 && p[0].abs() <= w + 1e-4 && p[1].abs() <= w + 1e-4
        };
        // One corner behind the eye and one far out to the right; then one wholly in front
        // that leaves the view on the right.
        for corners in [
            [[0.0, -1.0, -5.0], [20.0, -1.0, -5.0], [0.0, -1.0, 2.0]],
            [[0.0, -1.0, -5.0], [20.0, -1.0, -5.0], [0.0, -1.0, -8.0]],
        ] {
            let vertices = corners.map(|p| ground(p, 7)).to_vec();
            let (stream, slice) = clipped(vertices, vec![0, 1, 2], vec![], Some(clip));
            let cut = triangles(&stream, slice);
            assert!(!cut.is_empty(), "{corners:?} keeps its part in the view");
            for p in cut.iter().flatten() {
                assert!(inside(*p), "{p:?} of {corners:?} lies outside the planes");
            }
        }
    }

    #[test]
    fn a_triangle_wholly_behind_the_eye_is_dropped() {
        let vertices = vec![
            ground([0.0, -1.0, 5.0], 7),
            ground([1.0, -1.0, 2.0], 7),
            ground([-1.0, -1.0, 2.0], 7),
        ];
        let (stream, slice) = clipped(vertices, vec![0, 1, 2], vec![0, 1], Some(LOOKING_DOWN_Z));
        assert_eq!(slice.index_count, 0);
        assert_eq!(slice.edge_count, 0);
        assert_eq!(stream.vertices.len(), 3, "no crossing is added");
    }

    #[test]
    fn a_gouraud_triangle_is_left_to_the_gpu() {
        let gouraud = vec![
            ground([0.0, -1.0, 2.0], 7),
            ground([1.0, -1.0, -5.0], 8),
            ground([-1.0, -1.0, -5.0], 7),
        ];
        let (stream, slice) = clipped(gouraud, vec![0, 1, 2], vec![], Some(LOOKING_DOWN_Z));
        assert_eq!((slice.index_count, stream.vertices.len()), (3, 3));
    }

    #[test]
    fn a_cut_outline_edge_ends_at_its_triangles_crossing() {
        let vertices = vec![
            ground([0.0, -1.0, 2.0], 7),
            ground([1.0, -1.0, -5.0], 7),
            ground([-1.0, -1.0, -5.0], 7),
        ];
        let (stream, slice) = clipped(
            vertices,
            vec![0, 1, 2],
            vec![0, 1, 1, 2, 2, 0],
            Some(LOOKING_DOWN_Z),
        );
        let edges = &stream.edges[slice.edge_offset as usize..][..slice.edge_count as usize];
        assert_eq!(
            slice.edge_count, 6,
            "each edge keeps its part in front of the plane"
        );
        let indices = &stream.indices[..slice.index_count as usize];
        for &end in edges {
            assert!(end != 0, "no edge reaches the corner behind the eye");
            assert!(
                indices.contains(&end),
                "edge end {end} is not a triangle's vertex"
            );
        }
        assert_eq!(
            stream.vertices.len(),
            5,
            "the edges share the triangles' crossings"
        );
    }
}
